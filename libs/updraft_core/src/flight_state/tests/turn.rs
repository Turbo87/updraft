use super::*;

impl Track {
    /// Returns one line for each change of the turn value.
    fn turns(&self) -> String {
        self.changes_of(describe_turn)
    }

    fn straight(self, seconds: f64) -> Self {
        self.fly(seconds, (28., 28.), 0.)
    }
}

fn describe_turn(state: &FlightState) -> String {
    let turn = state.turn.map(|turn| {
        let status = format!("{:?}", turn.status).to_lowercase();
        format!("{status} {:?} since {}", turn.value, seconds(turn.since))
    });
    turn.unwrap_or_else(|| "unknown".to_owned())
}

/// Circles for 60 s and flies straight, 100 s after the start of the recording.
fn thermal(interval: f64, direction: f64) -> Track {
    Track::new(interval)
        .straight(100.)
        .turn(720. * direction, 12.)
        .straight(60.)
}

#[test]
fn circles_are_confirmed_after_half_a_circle() {
    insta::assert_snapshot!(thermal(1., 1.).turns(), @"
    1 s: unknown
    13 s: confirmed Straight since 1 s
    103 s: provisional CirclingRight since 100 s
    116 s: confirmed CirclingRight since 100 s
    175 s: confirmed Straight since 159 s
    ");
    insta::assert_snapshot!(thermal(1., -1.).turns(), @"
    1 s: unknown
    13 s: confirmed Straight since 1 s
    103 s: provisional CirclingLeft since 100 s
    116 s: confirmed CirclingLeft since 100 s
    175 s: confirmed Straight since 159 s
    ");
}

#[test]
fn fix_interval_changes_the_turn_times_only_slightly() {
    let intervals = [0.1, 0.2, 0.5, 2., 4., 10.];
    let results = intervals.map(|it| format!("{it} s:\n{}", thermal(it, -1.).turns()));
    insta::assert_snapshot!(results.join("\n\n"), @"
    0.1 s:
    0.1 s: unknown
    12.7 s: confirmed Straight since 0.1 s
    103.6 s: provisional CirclingLeft since 100 s
    115.3 s: confirmed CirclingLeft since 100 s
    175.6 s: confirmed Straight since 159.5 s

    0.2 s:
    0.2 s: unknown
    12.2 s: confirmed Straight since 0.2 s
    103.2 s: provisional CirclingLeft since 100.2 s
    116.2 s: confirmed CirclingLeft since 100.2 s
    175.2 s: confirmed Straight since 159.2 s

    0.5 s:
    0.5 s: unknown
    12.5 s: confirmed Straight since 0.5 s
    103.5 s: provisional CirclingLeft since 99.5 s
    115.5 s: confirmed CirclingLeft since 99.5 s
    175.5 s: confirmed Straight since 159.5 s

    2 s:
    2 s: unknown
    14 s: confirmed Straight since 2 s
    104 s: provisional CirclingLeft since 98 s
    116 s: confirmed CirclingLeft since 98 s
    176 s: confirmed Straight since 160 s

    4 s:
    4 s: unknown
    16 s: confirmed Straight since 4 s
    108 s: provisional CirclingLeft since 96 s
    120 s: confirmed CirclingLeft since 96 s
    176 s: confirmed Straight since 160 s

    10 s:
    10 s: unknown
    30 s: confirmed Straight since 10 s
    110 s: provisional CirclingLeft since 90 s
    120 s: confirmed CirclingLeft since 90 s
    180 s: confirmed Straight since 162 s
    ");
}

#[test]
fn change_of_direction_in_a_thermal_changes_the_circling_direction() {
    let track = Track::new(1.)
        .straight(100.)
        .turn(720., 12.)
        .turn(-720., 12.)
        .straight(60.);
    insta::assert_snapshot!(track.turns(), @"
    1 s: unknown
    13 s: confirmed Straight since 1 s
    103 s: provisional CirclingRight since 100 s
    116 s: confirmed CirclingRight since 100 s
    166 s: provisional CirclingLeft since 163 s
    178 s: confirmed CirclingLeft since 163 s
    235 s: confirmed Straight since 219 s
    ");
}

#[test]
fn course_reversal_is_no_confirmed_circling() {
    let track = Track::new(1.).straight(100.).turn(170., 12.).straight(60.);
    insta::assert_snapshot!(track.turns(), @"
    1 s: unknown
    13 s: confirmed Straight since 1 s
    103 s: provisional CirclingRight since 100 s
    130 s: confirmed Straight since 1 s
    ");
}

#[test]
fn correction_of_a_circle_does_not_end_the_circling() {
    let track = Track::new(1.)
        .straight(100.)
        .turn(400., 12.)
        .straight(5.)
        .turn(400., 12.)
        .turn(-40., 12.)
        .turn(400., 12.);
    insta::assert_snapshot!(track.turns(), @"
    1 s: unknown
    13 s: confirmed Straight since 1 s
    103 s: provisional CirclingRight since 100 s
    116 s: confirmed CirclingRight since 100 s
    ");
}

#[test]
fn circles_in_strong_wind_are_circling() {
    let track = Track::new(1.)
        .headwind(22.)
        .straight(100.)
        .turn(1_440., 12.)
        .straight(60.);
    insta::assert_snapshot!(track.turns(), @"
    1 s: unknown
    112 s: provisional CirclingRight since 100 s
    122 s: confirmed CirclingRight since 100 s
    235 s: confirmed Straight since 219 s
    ");
}

#[test]
fn weaving_in_a_wave_hover_is_no_confirmed_circling() {
    let mut track = Track::new(1.).headwind(28.).fly(60., (45., 45.), 2.);
    for _ in 0..10 {
        track = track.turn(25., 5.).turn(-50., 5.).turn(25., 5.);
    }
    insta::assert_snapshot!(track.turns(), @"
    1 s: unknown
    13 s: confirmed Straight since 1 s
    61 s: provisional CirclingRight since 59 s
    75 s: confirmed Straight since 1 s
    ");
}

#[test]
fn long_gap_makes_the_turn_unknown() {
    let circling = |gap: f64| {
        Track::new(1.)
            .straight(100.)
            .turn(720., 12.)
            .gap(gap)
            .turn(720., 12.)
            .turns()
    };
    insta::assert_snapshot!(circling(29.), @"
    1 s: unknown
    13 s: confirmed Straight since 1 s
    103 s: provisional CirclingRight since 100 s
    116 s: confirmed CirclingRight since 100 s
    ");
    insta::assert_snapshot!(circling(30.), @"
    1 s: unknown
    13 s: confirmed Straight since 1 s
    103 s: provisional CirclingRight since 100 s
    116 s: confirmed CirclingRight since 100 s
    191 s: unknown
    195 s: provisional CirclingRight since 192 s
    208 s: confirmed CirclingRight since 192 s
    ");
}

#[test]
fn repeated_position_keeps_the_turn_for_a_short_time() {
    let circling = |seconds: f64| {
        let track = Track::new(1.).straight(100.).turn(720., 12.);
        track.frozen(seconds, 0.).turn(720., 12.).turns()
    };
    insta::assert_snapshot!(circling(20.), @"
    1 s: unknown
    13 s: confirmed Straight since 1 s
    103 s: provisional CirclingRight since 100 s
    116 s: confirmed CirclingRight since 100 s
    ");
    insta::assert_snapshot!(circling(100.), @"
    1 s: unknown
    13 s: confirmed Straight since 1 s
    103 s: provisional CirclingRight since 100 s
    116 s: confirmed CirclingRight since 100 s
    191 s: unknown
    264 s: provisional CirclingRight since 261 s
    276 s: confirmed CirclingRight since 261 s
    ");
}

#[test]
fn single_position_error_does_not_end_the_circling() {
    let mut track = thermal(1., 1.);
    let expected = track.turns();
    track.samples[140].sample.position = LatLon::from_degrees(47.1, 10.);
    assert_eq!(track.turns(), expected);
}

#[test]
fn turn_is_unknown_on_the_ground() {
    let track = Track::new(1.)
        .parked(60.)
        .takeoff()
        .turn(720., 12.)
        .straight(30.)
        .landing()
        .fly(90., (0., 0.), 0.);
    insta::assert_snapshot!(track.turns(), @"
    1 s: unknown
    74 s: confirmed Straight since 69 s
    135 s: provisional CirclingRight since 132 s
    148 s: confirmed CirclingRight since 132 s
    207 s: confirmed Straight since 191 s
    312 s: unknown
    ");
}

#[test]
fn turn_continues_during_a_provisional_landing() {
    let track = Track::new(1.)
        .headwind(25.)
        .fly(120., (45., 45.), 2.)
        .fly(10., (45., 25.), 0.)
        .fly(11., (25., 25.), 0.)
        .fly(60., (45., 45.), 0.);
    assert!(track.changes().contains("provisional ground"));
    insta::assert_snapshot!(track.turns(), @"
    1 s: unknown
    13 s: confirmed Straight since 1 s
    ");
}
