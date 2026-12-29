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

    /// Returns one line for each change of the engine runs that the contest scores use.
    fn scored_engine_runs(&self) -> String {
        self.detection_changes(|detection| {
            let runs = detection.scored_flight().engine_runs;
            let runs = runs.iter().map(|run| {
                let start = seconds(run.start.utc.unix_milliseconds());
                let stop = run.stop.map(|stop| seconds(stop.utc.unix_milliseconds()));
                format!("{start} to {}", stop.as_deref().unwrap_or("now"))
            });
            runs.collect::<Vec<_>>().join(", ")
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
fn distance_of_an_engine_run_does_not_count() {
    let track = engine_run_after_the_release();
    let mut detection = FlightStateDetection::default();
    let mut scorer = ContestScorer::default();
    for stored in &track.samples {
        detection.observe(stored);
        scorer.push(stored.sample);
    }
    let flight = detection.scored_flight();
    scorer.start_at(flight.start);
    scorer.split_at(flight.engine_runs);
    let result = assert_some!(scorer.solve_while(None, || true));
    let route = &result.best.routes[0];
    let points = route.points.iter().map(|it| seconds(it.unix_milliseconds));
    let points = points.collect::<Vec<_>>().join(", ");
    let distance = route.distance_meters / 1_000.;
    insta::assert_snapshot!(format!("{distance:.1} km, {points}"), @"24.3 km, 972 s, 1872 s");
}

#[test]
fn only_confirmed_engine_runs_divide_the_score() {
    let track = engine_run_after_the_release().noise(900).climb(20.);
    let track = track.noise(20).glide(60.).noise(900).climb(60.);
    insta::assert_snapshot!(track.noise(20).glide(60.).scored_engine_runs(), @"
    903 s: 873 s to now
    980 s: 873 s to 972 s
    1983 s: 873 s to 972 s, 1953 s to now
    2020 s: 873 s to 972 s, 1953 s to 2012 s
    ");
}

#[test]
fn engine_run_ends_at_the_last_noise_when_the_level_is_missing() {
    let track = Track::new(1.).noise(20).straight(60.);
    let track = track.noise(900).climb(100.).gap(40.).climb(60.);
    let track = track.noise(None).straight(60.);
    insta::assert_snapshot!(track.scored_engine_runs(), @"
    91 s: 61 s to now
    201 s: 61 s to 160 s
    231 s: 61 s to 160 s, 201 s to now
    291 s: 61 s to 160 s, 201 s to 260 s
    ");
}
