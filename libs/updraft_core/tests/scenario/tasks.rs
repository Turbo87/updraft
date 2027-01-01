use super::support::core_with_external_device;
use claims::assert_ok;
use updraft_core::{
    Bytes, ChangeTask, Core, Effect, NavigationTarget, RuleSet, SetNavigationTarget, TaskCommand,
    TaskId, TaskPoint, TaskRules, Timestamp, Topic,
};

/// Sets a task with a start, a turnpoint, and a finish on the equator, each with a cylinder of 500 m.
fn set_task(core: &mut Core) {
    let points = [(0, 0.), (1, 0.02), (2, 0.04)].map(|(id, longitude_degrees)| {
        let target = NavigationTarget::Waypoint {
            name: "Point".into(),
            latitude_degrees: 0.,
            longitude_degrees,
            elevation_meters: Some(0.),
        };
        TaskPoint {
            zone: Some(RuleSet::GrandPrix.zones().turnpoint),
            ..TaskPoint::new(id, target)
        }
    });
    let points = points.into();
    let rules = TaskRules::default();
    let change = ChangeTask::new(TaskId::default(), TaskCommand::Edit { points, rules });
    assert_ok!(core.apply(change, Timestamp::default()).response);
}

/// Accepts the last start and returns the effects.
fn accept_start(core: &mut Core, at: Timestamp) -> Vec<Effect> {
    let accept = ChangeTask::new(TaskId::default(), TaskCommand::AcceptStart);
    let update = core.apply(accept, at);
    assert_ok!(update.response);
    update.effects
}

#[test]
fn replayed_nmea_positions_advance_the_task_while_a_goto_remains_selected() {
    let (mut core, device_id) = core_with_external_device();
    set_task(&mut core);
    assert_ok!(
        core.apply(
            ChangeTask::new(TaskId::default(), TaskCommand::Select { id: 0 }),
            Timestamp::default()
        )
        .response
    );
    assert_ok!(
        core.apply(
            SetNavigationTarget(Some(NavigationTarget::Traffic {
                id: updraft_core::TrafficTargetId::new(
                    updraft_core::TrafficTargetIdType::Address,
                    0xABC123
                )
            })),
            Timestamp::default()
        )
        .response
    );
    let mut progress = Vec::new();
    for (index, longitude_minutes) in [0., 0.36, 0.84, 1.56, 2.4].into_iter().enumerate() {
        let seconds = index + 1;
        let sentence = format!(
            "$GPRMC,1200{seconds:02}.00,A,0000.000,N,000{longitude_minutes:06.3},E,60.0,90.0,200926,,,A\r\n"
        );
        let at = Timestamp::from_millis(seconds as u64 * 1000);
        let bytes = Bytes::new(device_id, sentence.into_bytes());
        let mut effects = core.apply(bytes, at).effects;
        if index == 1 {
            effects.extend(accept_start(&mut core, at));
        }
        for effect in effects {
            if let Effect::Emit(Topic::Task(task)) = effect {
                progress.push(serde_json::json!({"target":task.target,"progress":task.progress}));
            }
        }
    }
    assert_eq!(progress.len(), 3);
    insta::assert_json_snapshot!(progress);
    claims::assert_some_eq!(
        core.apply(
            updraft_core::GetNavigationTarget,
            Timestamp::from_millis(5000)
        )
        .response,
        NavigationTarget::Traffic {
            id: updraft_core::TrafficTargetId::new(
                updraft_core::TrafficTargetIdType::Address,
                0xABC123
            )
        }
    );
}

#[test]
fn batched_position_reports_do_not_skip_task_crossings() {
    check_batched_positions(false, 43_200);
}

#[test]
fn batched_gga_reports_do_not_skip_task_crossings() {
    check_batched_positions(true, 43_200);
}

#[test]
fn batched_gga_reports_cross_midnight() {
    check_batched_positions(true, 86_398);
}

fn check_batched_positions(gga: bool, start_seconds: usize) {
    let (mut core, device_id) = core_with_external_device();
    set_task(&mut core);
    assert_ok!(
        core.apply(
            ChangeTask::new(TaskId::default(), TaskCommand::Select { id: 0 }),
            Timestamp::default()
        )
        .response
    );
    let clock = |index: usize| {
        let seconds = (start_seconds + index) % 86_400;
        format!(
            "{:02}{:02}{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    };
    // GGA reports only a time of day. The dated RMC gives it the UTC date.
    let date = gga.then(|| {
        format!(
            "$GPRMC,{}.00,A,0000.000,N,00000.000,E,60.0,90.0,200926,,,A\r\n",
            clock(0)
        )
    });
    let data = [0., 0.36, 0.84, 1.56, 2.4]
        .into_iter()
        .enumerate()
        .map(|(index, minutes)| {
            if gga {
                let clock = clock(index);
                return format!(
                    "$GPGGA,{clock}.00,0000.000,N,000{minutes:06.3},E,1,08,1.0,1000.0,M,0.0,M,,\r\n"
                );
            }
            format!(
                "$GPRMC,1200{:02}.00,A,0000.000,N,000{minutes:06.3},E,60.0,90.0,200926,,,A\r\n",
                index + 1
            )
        })
        .collect::<String>();
    let data = date.unwrap_or_default() + &data;
    core.apply(
        Bytes::new(device_id, data.into_bytes()),
        Timestamp::from_millis(5000),
    );
    accept_start(&mut core, Timestamp::from_millis(5000));
    let is_finished = |topic: &Topic| match topic {
        Topic::Task(task) => matches!(task.progress.reached[..], [.., Some(_)]),
        _ => false,
    };
    assert!(core.topics().iter().any(is_finished));
}
