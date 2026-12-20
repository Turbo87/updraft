use super::*;
use crate::ContestScorer;
use claims::assert_some;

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

/// Glides after the release, climbs with the engine from 872 s to 972 s, and glides again.
fn engine_run_after_the_release() -> Track {
    let track = Track::new(1.).noise(20).aerotow(200.).glide(600.);
    let track = track.noise(900).climb(100.);
    track.noise(20).glide(900.)
}

#[test]
fn distance_of_an_engine_run_counts() {
    let track = engine_run_after_the_release();
    let mut detection = FlightStateDetection::default();
    let mut scorer = ContestScorer::default();
    for stored in &track.samples {
        detection.observe(stored);
        scorer.push(stored.sample);
    }
    scorer.start_at(detection.scored_flight().start);
    let result = assert_some!(scorer.solve_while(None, || true));
    let route = &result.best.routes[0];
    let points = route.points.iter().map(|it| seconds(it.unix_milliseconds));
    let points = points.collect::<Vec<_>>().join(", ");
    let distance = route.distance_meters / 1_000.;
    insta::assert_snapshot!(format!("{distance:.1} km, {points}"), @"43.2 km, 278 s, 1872 s");
}
