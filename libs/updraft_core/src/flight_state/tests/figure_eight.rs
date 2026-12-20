use super::*;

impl Track {
    /// Returns one line for each change of the figure-eight pattern.
    fn figure_eights(&self) -> String {
        self.changes_of(|state| {
            let since = state.figure_eight.map(|it| seconds(it.since));
            since.map_or("none".to_owned(), |since| format!("since {since}"))
        })
    }

    /// Flies turns of 20 s to alternating sides, with crossing straight parts of 10 s between them.
    fn eights(mut self, turns: usize) -> Self {
        for index in 0..turns {
            let side = if index % 2 == 0 { 1. } else { -1. };
            self = self.turn(240. * side, 12.).straight(10.);
        }
        self
    }
}

#[test]
fn compact_figure_eight_shows_in_the_third_turn() {
    let track = Track::new(1.).straight(100.);
    insta::assert_snapshot!(track.eights(5).straight(100.).figure_eights(), @"
    1 s: none
    171 s: since 100 s
    331 s: none
    ");
}

#[test]
fn long_beats_are_a_figure_eight_pattern() {
    let track = Track::new(1.)
        .straight(100.)
        .turn(180., 10.)
        .straight(60.)
        .turn(-180., 10.)
        .straight(60.)
        .turn(180., 10.)
        .straight(60.)
        .turn(-180., 10.)
        .straight(100.);
    insta::assert_snapshot!(track.figure_eights(), @"
    1 s: none
    269 s: since 100 s
    429 s: none
    ");
}

#[test]
fn small_turn_between_two_turns_does_not_end_the_pattern() {
    let track = Track::new(1.).straight(100.).eights(2);
    let track = track.turn(60., 10.).turn(-60., 10.).straight(10.).eights(1);
    insta::assert_snapshot!(track.figure_eights(), @"
    1 s: none
    193 s: since 100 s
    ");
}

#[test]
fn fix_interval_changes_the_pattern_times_only_slightly() {
    let intervals = [0.1, 0.2, 0.5, 2., 4., 10.];
    let results = intervals.map(|interval| {
        let track = Track::new(interval).straight(100.).eights(5).straight(100.);
        format!("{interval} s:\n{}", track.figure_eights())
    });
    insta::assert_snapshot!(results.join("\n\n"), @"
    0.1 s:
    0.1 s: none
    171.1 s: since 100 s
    325 s: none

    0.2 s:
    0.2 s: none
    171.2 s: since 100.2 s
    329.2 s: none

    0.5 s:
    0.5 s: none
    171.5 s: since 99.5 s
    327.5 s: none

    2 s:
    2 s: none
    172 s: since 98 s
    328 s: none

    4 s:
    4 s: none
    180 s: since 96 s
    336 s: none

    10 s:
    10 s: none
    ");
}

#[test]
fn turns_of_less_than_120_degrees_are_no_pattern() {
    let mut track = Track::new(1.).straight(100.);
    for _ in 0..4 {
        track = track.turn(100., 10.).straight(20.);
        track = track.turn(-100., 10.).straight(20.);
    }
    assert_eq!(track.figure_eights(), "1 s: none");
}

/// The glider does not return to the first turn. This is typical for the search for a thermal.
#[test]
fn alternating_turns_that_move_on_are_no_pattern() {
    let mut track = Track::new(1.).straight(100.);
    for _ in 0..4 {
        track = track.turn(180., 12.).turn(-180., 12.);
    }
    assert_eq!(track.figure_eights(), "1 s: none");
}

#[test]
fn turns_to_the_same_side_are_no_pattern() {
    let mut track = Track::new(1.).straight(100.);
    for _ in 0..4 {
        track = track.turn(180., 12.).straight(20.);
    }
    assert_eq!(track.figure_eights(), "1 s: none");
}

#[test]
fn changes_of_direction_in_a_thermal_are_no_pattern() {
    let mut track = Track::new(1.).straight(100.);
    for _ in 0..2 {
        track = track.turn(720., 12.).turn(-720., 12.);
    }
    assert_eq!(track.figure_eights(), "1 s: none");
}

#[test]
fn full_circle_ends_the_pattern() {
    let track = Track::new(1.).straight(100.).eights(4);
    insta::assert_snapshot!(track.turn(720., 12.).figure_eights(), @"
    1 s: none
    171 s: since 100 s
    246 s: none
    ");
}

#[test]
fn pattern_continues_only_after_a_short_gap() {
    let track = |gap| Track::new(1.).straight(100.).eights(4).gap(gap);
    insta::assert_snapshot!(track(20.).straight(10.).figure_eights(), @"
    1 s: none
    171 s: since 100 s
    ");
    insta::assert_snapshot!(track(30.).straight(10.).figure_eights(), @"
    1 s: none
    171 s: since 100 s
    251 s: none
    ");
}

#[test]
fn pattern_shows_only_between_takeoff_and_landing() {
    let track = Track::new(1.)
        .parked(60.)
        .takeoff()
        .eights(4)
        .landing()
        .parked(90.);
    insta::assert_snapshot!(track.figure_eights(), @"
    1 s: none
    203 s: since 132 s
    319 s: none
    ");
}
