use super::*;

impl Track {
    /// Returns one line for each change of the start of the contest score.
    fn score_starts(&self) -> String {
        self.detection_changes(|detection| match detection.scored_flight().start {
            ScoreStart::FirstFix => "first fix".to_owned(),
            ScoreStart::NewestFix => "newest fix".to_owned(),
            ScoreStart::At(utc) => seconds(utc.unix_milliseconds()),
        })
    }
}

#[test]
fn score_starts_at_the_confirmed_release_of_the_latest_flight() {
    let flight = |track: Track| track.aerotow(200.).glide(120.).landing().parked(90.);
    let track = flight(flight(Track::new(1.)));
    insta::assert_snapshot!(track.score_starts(), @"
    1 s: first fix
    73 s: newest fix
    293 s: 278 s
    635 s: newest fix
    855 s: 840 s
    ");
}

#[test]
fn score_starts_at_the_takeoff_after_a_gap_in_the_launch() {
    let track = Track::new(1.).aerotow(120.).gap(60.).tow(60.).glide(120.);
    insta::assert_snapshot!(track.score_starts(), @"
    1 s: first fix
    73 s: newest fix
    253 s: 68 s
    ");
}

#[test]
fn score_starts_at_the_takeoff_after_a_landing_without_a_release() {
    let track = Track::new(1.).aerotow(15.);
    let track = track.fly(10., (25., 25.), -3.).fly(8., (22., 0.), 0.);
    insta::assert_snapshot!(track.parked(90.).score_starts(), @"
    1 s: first fix
    73 s: newest fix
    117 s: 68 s
    ");
}

#[test]
fn score_starts_at_the_first_fix_after_a_start_in_the_air() {
    let track = Track::new(1.).tow(200.).glide(120.);
    insta::assert_snapshot!(track.score_starts(), @"1 s: first fix");
}
