use super::super::*;
use super::support::*;
use crate::{
    Contest, ContestCalculated, ContestResult, RestoreRecording, StartNewFlight, StoredSample,
};
use claims::{assert_none, assert_some_eq};

/// 2026-01-01T12:00:00Z
const UTC: i64 = 1_767_268_800_000;
const HOURS: i64 = 60 * 60 * 1000;

fn utc_fix(utc: i64) -> InternalGps {
    InternalGps::new(Fix {
        fix_time: Some(UtcInstant::from_unix_milliseconds(utc)),
        ..fix(50.0, 6.0)
    })
}

fn contest_topics(effects: Vec<Effect>) -> Vec<Option<Contest>> {
    effects
        .into_iter()
        .filter_map(|effect| match effect {
            Effect::Emit(Topic::Contest(contest)) => Some(contest),
            _ => None,
        })
        .collect()
}

fn current_contest(core: &Core) -> Option<Contest> {
    core.topics()
        .into_iter()
        .find_map(|topic| match topic {
            Topic::Contest(contest) => Some(contest),
            _ => None,
        })
        .expect("the contest topic should be published")
}

fn contest(recording_start: i64, result: Option<ContestResult>) -> Contest {
    Contest {
        recording_start,
        result: result.map(Box::new),
    }
}

fn result() -> ContestResult {
    ContestResult {
        last_fix: UTC,
        routes: Vec::new(),
        weglide_free: Default::default(),
        dmst_free: Default::default(),
        olc_plus: Default::default(),
        weglide_speed: Default::default(),
        dmst_speed: Default::default(),
        speed_olc: Default::default(),
        home_projection: None,
        closing_triangle: None,
        closing_out_and_return: None,
    }
}

fn calculated(recording_start: i64) -> ContestCalculated {
    ContestCalculated {
        recording_start: UtcInstant::from_unix_milliseconds(recording_start),
        result: result(),
    }
}

#[test]
fn recording_without_a_result_is_published_once() {
    let mut core = Core::new(SettingsSnapshot::default());
    assert_none!(current_contest(&core));

    let mut topics = contest_topics(core.apply(utc_fix(UTC), at(0)).effects);
    topics.extend(contest_topics(
        core.apply(utc_fix(UTC + 1_000), at(1_000)).effects,
    ));

    assert_eq!(topics, [Some(contest(UTC, None))]);
    assert_eq!(current_contest(&core), topics[0]);
}

#[test]
fn result_of_the_current_recording_is_published() {
    let mut core = Core::new(SettingsSnapshot::default());
    core.apply(utc_fix(UTC), at(0));

    let topics = contest_topics(core.apply(calculated(UTC), at(1)).effects);

    assert_eq!(topics, [Some(contest(UTC, Some(result())))]);
    assert_eq!(current_contest(&core), topics[0]);
    assert_eq!(
        contest_topics(core.apply(calculated(UTC), at(2)).effects),
        []
    );
}

#[test]
fn new_recording_removes_the_result_and_ignores_a_late_one() {
    let mut core = Core::new(SettingsSnapshot::default());
    core.apply(utc_fix(UTC), at(0));
    core.apply(calculated(UTC), at(1));
    core.apply(StartNewFlight, at(2));
    let start = UTC + 1_000;

    let topics = contest_topics(core.apply(utc_fix(start), at(1_000)).effects);
    assert_eq!(topics, [Some(contest(start, None))]);

    let topics = contest_topics(core.apply(calculated(UTC), at(1_001)).effects);
    assert_eq!(topics, []);
    assert_some_eq!(current_contest(&core), contest(start, None));
}

fn restore(core: &mut Core, age: i64) {
    let mut recording = Core::new(SettingsSnapshot::default());
    let effects = recording.apply(utc_fix(UTC), at(0)).effects;
    let samples = effects.into_iter().filter_map(|effect| match effect {
        Effect::StartRecording(sample) => Some(StoredSample {
            sample,
            terrain_elevation_meters: None,
        }),
        _ => None,
    });
    let input = RestoreRecording {
        samples: samples.collect(),
        stored_utc: Some(UtcInstant::from_unix_milliseconds(UTC)),
        utc: UtcInstant::from_unix_milliseconds(UTC + age),
    };
    core.apply(input, at(0));
}

#[test]
fn restored_recording_waits_for_its_result() {
    let mut core = Core::new(SettingsSnapshot::default());
    restore(&mut core, HOURS);
    assert_some_eq!(current_contest(&core), contest(UTC, None));
}

#[test]
fn discarded_recording_has_no_contest() {
    let mut core = Core::new(SettingsSnapshot::default());
    restore(&mut core, 4 * HOURS);
    core.apply(calculated(UTC), at(1));
    assert_none!(current_contest(&core));
}

#[test]
fn result_with_a_later_fix_than_the_recording_is_ignored() {
    let mut core = Core::new(SettingsSnapshot::default());
    core.apply(utc_fix(UTC), at(0));
    let mut late = calculated(UTC);
    late.result.last_fix = UTC + 1_000;

    assert_eq!(contest_topics(core.apply(late, at(1)).effects), []);
}
