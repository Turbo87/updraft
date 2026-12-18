use super::*;
use claims::{assert_none, assert_some};
use igcfile::{Policy, Reader, Record};
use updraft_units::{Length, MslAltitude};

/// 2026-01-01T12:00:00Z
const UTC: i64 = 1_767_268_800_000;

fn sample(seconds: i64, latitude_degrees: f64, longitude_degrees: f64) -> Sample {
    Sample {
        utc: UtcInstant::from_unix_milliseconds(UTC + seconds * 1_000),
        position: updraft_geo::LatLon::from_degrees(latitude_degrees, longitude_degrees),
        altitude_msl: Some(MslAltitude::new(Length::from_meters(1_000.))),
        vario: None,
        vertical_speed: None,
        netto: None,
        relative_vario: None,
        estimated_netto: None,
        estimated_relative_vario: None,
        wind: None,
    }
}

/// Flies to the east with one sample for each minute. Each step is 0.02°,
/// which is about 1.4 km at 50°N.
fn leg(start_minute: i64, latitude_degrees: f64, steps: i64) -> impl Iterator<Item = Sample> {
    (0..=steps).map(move |step| {
        let longitude_degrees = 6. + step as f64 * 0.02;
        sample(
            (start_minute + step) * 60,
            latitude_degrees,
            longitude_degrees,
        )
    })
}

fn solve(samples: impl IntoIterator<Item = Sample>) -> ContestResult {
    let mut scorer = ContestScorer::default();
    for sample in samples {
        scorer.push(sample);
    }
    assert_some!(scorer.solve_while(|| true))
}

fn describe(result: &ContestResult) -> String {
    let mut lines = vec![format!("last fix: {} s", (result.last_fix - UTC) / 1_000)];
    for (index, route) in result.routes.iter().enumerate() {
        let seconds = route
            .points
            .iter()
            .map(|point| (point.unix_milliseconds - UTC) / 1_000);
        lines.push(format!(
            "{index}: {:?} {:.1} km, points at {:?} s",
            route.kind,
            route.distance_meters / 1_000.,
            seconds.collect::<Vec<_>>(),
        ));
    }
    for (name, score) in [
        ("WeGlide Free", &result.weglide_free),
        ("DMSt free flight", &result.dmst_free),
        ("OLC Plus", &result.olc_plus),
        ("WeGlide Speed", &result.weglide_speed),
        ("DMSt speed", &result.dmst_speed),
        ("Speed-OLC", &result.speed_olc),
    ] {
        let ContestScore { points, routes } = score;
        lines.push(format!("{name}: {points:.1} points, routes {routes:?}"));
    }
    lines.join("\n")
}

fn recorded_flight() -> Vec<Sample> {
    let recording = include_str!("../../../../testdata/weglide_1141558.igc");
    Reader::new(recording, Policy::lenient())
        .filter_map(Result::ok)
        .filter_map(|line| {
            let (Record::B(record), Some(timestamp)) = (line.record, line.timestamp) else {
                return None;
            };
            let seconds = timestamp.nanoseconds / 1_000_000_000;
            let altitude = Length::from_meters(record.gnss_altitude.into());
            Some(Sample {
                altitude_msl: Some(MslAltitude::new(altitude)),
                ..sample(seconds, record.lat(), record.lon())
            })
        })
        .collect()
}

#[test]
fn recorded_flight_has_all_routes_and_scores() {
    insta::assert_snapshot!(describe(&solve(recorded_flight())));
}

#[test]
fn solve_after_each_sample_gives_the_result_of_one_solve() {
    let samples: Vec<_> = leg(0, 50., 20).chain(leg(40, 50.1, 30)).collect();
    let mut scorer = ContestScorer::default();
    let mut result = None;
    for &sample in &samples {
        scorer.push(sample);
        result = scorer.solve_while(|| true);
    }
    assert_eq!(assert_some!(result), solve(samples));
}

#[test]
fn no_usable_sample_gives_no_result() {
    let mut scorer = ContestScorer::default();
    assert_none!(scorer.solve_while(|| true));
    scorer.push(Sample {
        altitude_msl: None,
        ..sample(0, 50., 6.)
    });
    assert_none!(scorer.solve_while(|| true));
}

#[test]
fn one_sample_gives_scores_without_routes() {
    insta::assert_snapshot!(describe(&solve([sample(0, 50., 6.)])), @r"
    last fix: 0 s
    WeGlide Free: 0.0 points, routes []
    DMSt free flight: 0.0 points, routes []
    OLC Plus: 0.0 points, routes []
    WeGlide Speed: 0.0 points, routes []
    DMSt speed: 0.0 points, routes []
    Speed-OLC: 0.0 points, routes []
    ");
}

#[test]
fn sample_without_altitude_is_not_used() {
    let mut samples: Vec<_> = leg(0, 50., 20).collect();
    samples[20].altitude_msl = None;
    assert_eq!(solve(samples), solve(leg(0, 50., 19)));
}

#[test]
fn bad_fix_is_not_used() {
    let mut samples: Vec<_> = leg(0, 50., 20).collect();
    let without = [&samples[..10], &samples[11..]].concat();
    samples[10] = sample(10 * 60, 55., 6.2);
    assert_eq!(solve(samples), solve(without));
}

#[test]
fn unconfirmed_jump_is_not_used_yet() {
    let samples = leg(0, 50., 20).chain(leg(21, 55., 2));
    assert_eq!(solve(samples), solve(leg(0, 50., 20)));
}

#[test]
fn longer_section_after_a_jump_gives_the_result() {
    let samples = leg(0, 50., 10).chain(leg(11, 55., 20));
    assert_eq!(solve(samples), solve(leg(11, 55., 20)));
}

#[test]
fn longer_section_before_a_jump_keeps_its_scores() {
    let samples = leg(0, 50., 20).chain(leg(21, 55., 10));
    let expected = ContestResult {
        last_fix: UTC + 31 * 60_000,
        ..solve(leg(0, 50., 20))
    };
    assert_eq!(solve(samples), expected);
}

#[test]
fn interrupted_solve_continues_with_the_next_call() {
    let samples: Vec<_> = leg(0, 50., 20).collect();
    let mut scorer = ContestScorer::default();
    for &sample in &samples {
        scorer.push(sample);
    }
    assert_none!(scorer.solve_while(|| false));
    assert_eq!(assert_some!(scorer.solve_while(|| true)), solve(samples));
}
