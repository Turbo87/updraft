use super::*;
use claims::{assert_none, assert_some, assert_some_eq};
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
        engine_noise_level: None,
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
    solve_from(ScoreStart::FirstFix, samples)
}

fn solve_from(start: ScoreStart, samples: impl IntoIterator<Item = Sample>) -> ContestResult {
    let mut scorer = ContestScorer::default();
    for sample in samples {
        scorer.push(sample);
    }
    scorer.start_at(start);
    assert_some!(scorer.solve_while(None, || true))
}

fn at_minute(minute: i64) -> ScoreStart {
    ScoreStart::At(UtcInstant::from_unix_milliseconds(UTC + minute * 60_000))
}

fn describe(result: &ContestResult) -> String {
    let mut lines = vec![format!("last fix: {} s", (result.last_fix - UTC) / 1_000)];
    for (index, route) in result.best.routes.iter().enumerate() {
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
        ("WeGlide Free", &result.best.weglide_free),
        ("DMSt free flight", &result.best.dmst_free),
        ("OLC Plus", &result.best.olc_plus),
        ("WeGlide Speed", &result.best.weglide_speed),
        ("DMSt speed", &result.best.dmst_speed),
        ("Speed-OLC", &result.best.speed_olc),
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

/// Returns the current part that a result must have when `part` gives the scores of this part.
fn current_part(start_minute: i64, part: ContestResult) -> Option<ContestPart> {
    Some(ContestPart {
        start: UTC + start_minute * 60_000,
        scores: part.best,
    })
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
        result = scorer.solve_while(None, || true);
    }
    // Many triangles of this track have the same size, so the choice can differ.
    let [result, expected] = [assert_some!(result), solve(samples)].map(|result| ContestResult {
        closing_triangle: None,
        ..result
    });
    assert_eq!(result, expected);
}

#[test]
fn no_usable_sample_gives_no_result() {
    let mut scorer = ContestScorer::default();
    assert_none!(scorer.solve_while(None, || true));
    scorer.push(Sample {
        altitude_msl: None,
        ..sample(0, 50., 6.)
    });
    assert_none!(scorer.solve_while(None, || true));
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
    let after = solve(leg(11, 55., 20));
    let expected = ContestResult {
        current_part: current_part(11, after.clone()),
        ..after
    };
    assert_eq!(solve(samples), expected);
}

#[test]
fn longer_section_before_a_jump_keeps_its_scores() {
    let samples = leg(0, 50., 20).chain(leg(21, 55., 10));
    let after = solve(leg(21, 55., 10));
    let expected = ContestResult {
        best: solve(leg(0, 50., 20)).best,
        current_part: current_part(21, after.clone()),
        ..after
    };
    assert_eq!(solve(samples), expected);
}

#[test]
fn samples_before_the_start_do_not_count() {
    let expected = solve(leg(0, 50., 20).skip(5));
    assert_eq!(solve_from(at_minute(5), leg(0, 50., 20)), expected);
}

#[test]
fn launch_gives_no_distance_until_the_release_is_known() {
    let samples: Vec<_> = leg(0, 50., 20).collect();
    let mut scorer = ContestScorer::default();
    scorer.push(samples[0]);
    scorer.start_at(ScoreStart::NewestFix);
    for &sample in &samples[1..=10] {
        scorer.push(sample);
        let result = assert_some!(scorer.solve_while(None, || true));
        assert_eq!(result, solve([sample]));
    }

    scorer.start_at(at_minute(5));
    for &sample in &samples[11..] {
        scorer.push(sample);
    }
    let result = assert_some!(scorer.solve_while(None, || true));
    assert_eq!(result, solve(samples[5..].iter().copied()));
}

#[test]
fn samples_that_arrive_after_a_later_start_do_not_count() {
    let samples: Vec<_> = leg(0, 50., 20).collect();
    let mut scorer = ContestScorer::default();
    scorer.push(samples[0]);
    scorer.start_at(at_minute(5));
    assert_none!(scorer.solve_while(None, || true));
    for &sample in &samples[1..] {
        scorer.push(sample);
    }
    let result = assert_some!(scorer.solve_while(None, || true));
    assert_eq!(result, solve(samples[5..].iter().copied()));
}

#[test]
fn bad_fix_is_not_the_newest_fix() {
    let bad = sample(21 * 60, 55., 6.4);
    let result = solve_from(ScoreStart::NewestFix, leg(0, 50., 20).chain([bad]));
    assert_eq!(result, solve(leg(0, 50., 20).skip(20)));
}

#[test]
fn start_keeps_the_sections_of_a_jump() {
    let samples = || leg(0, 50., 20).chain(leg(21, 55., 10));
    let expected = solve(samples().skip(5));
    assert_eq!(solve_from(at_minute(5), samples()), expected);
    let expected = solve(leg(21, 55., 10).skip(2));
    assert_eq!(solve_from(at_minute(23), samples()), expected);
}

/// An engine run between two minutes, or up to now without a `stop`.
fn engine_run(start: i64, stop: Option<i64>) -> EngineRun {
    let at_minute = |minute| sample(minute * 60, 50., 6.);
    EngineRun {
        start: at_minute(start),
        stop: stop.map(at_minute),
        is_self_launch: false,
    }
}

#[test]
fn engine_run_divides_the_flight() {
    let before = solve(leg(0, 50., 30).take(11));
    let samples: Vec<_> = leg(0, 50., 30).collect();
    let mut scorer = ContestScorer::default();
    for &sample in &samples[..=12] {
        scorer.push(sample);
    }

    // The newest fix gives the current part while the engine runs.
    scorer.split_at(vec![engine_run(10, None)]);
    for (minute, &sample) in (13..).zip(&samples[13..=16]) {
        scorer.push(sample);
        let now = solve([sample]);
        let expected = ContestResult {
            best: before.best.clone(),
            current_part: current_part(minute, now.clone()),
            ..now
        };
        assert_some_eq!(scorer.solve_while(None, || true), expected);
    }

    scorer.split_at(vec![engine_run(10, Some(15))]);
    for (minutes, best_part) in [(17..=20, 0..=10), (21..=30, 15..=30)] {
        let last = *minutes.end();
        for &sample in &samples[minutes] {
            scorer.push(sample);
        }
        let after = solve(samples[15..=last].iter().copied());
        let expected = ContestResult {
            best: solve(samples[best_part].iter().copied()).best,
            current_part: current_part(15, after.clone()),
            ..after
        };
        assert_some_eq!(scorer.solve_while(None, || true), expected);
    }
}

#[test]
fn engine_run_at_the_start_gives_only_one_part() {
    let mut scorer = ContestScorer::default();
    for sample in leg(0, 50., 20) {
        scorer.push(sample);
    }
    scorer.start_at(at_minute(5));
    scorer.split_at(vec![engine_run(2, Some(7))]);
    let expected = solve(leg(0, 50., 20).skip(7));
    assert_some_eq!(scorer.solve_while(None, || true), expected);
}

#[test]
fn position_jump_in_an_engine_run_gives_no_part() {
    let mut scorer = ContestScorer::default();
    for sample in leg(0, 50., 11).chain(leg(12, 55., 20)) {
        scorer.push(sample);
    }
    scorer.split_at(vec![engine_run(10, Some(15))]);
    let after = solve(leg(12, 55., 20).skip(3));
    let expected = ContestResult {
        current_part: current_part(15, after.clone()),
        ..after
    };
    assert_some_eq!(scorer.solve_while(None, || true), expected);
}

#[test]
fn interrupted_solve_continues_with_the_next_call() {
    let samples: Vec<_> = leg(0, 50., 20).collect();
    let mut scorer = ContestScorer::default();
    for &sample in &samples {
        scorer.push(sample);
    }
    assert_none!(scorer.solve_while(None, || false));
    assert_eq!(
        assert_some!(scorer.solve_while(None, || true)),
        solve(samples)
    );
}

/// Solves with a way home to 50°N 6°E and a glide ratio of 40.
fn solve_with_home(
    samples: impl IntoIterator<Item = Sample>,
    arrival_altitude_meters: f64,
) -> HomeProjection {
    let mut scorer = ContestScorer::default();
    for sample in samples {
        scorer.push(sample);
    }
    let home = HomeGlide {
        position: updraft_geo::LatLon::from_degrees(50., 6.),
        arrival_altitude: MslAltitude::new(Length::from_meters(arrival_altitude_meters)),
        glide_ratio: 40.,
    };
    let result = assert_some!(scorer.solve_while(Some(home), || true));
    assert_some!(result.home_projection)
}

fn describe_projected(route: &ProjectedRoute) -> String {
    let seconds = route.points.iter().map(|point| {
        let seconds = (point.unix_milliseconds - UTC) / 1_000;
        seconds.to_string()
    });
    let finish = route.finish_on_way_home.map(|position| {
        let LatLon {
            latitude_degrees,
            longitude_degrees,
        } = position;
        format!("{latitude_degrees:.3} {longitude_degrees:.3}")
    });
    let points: Vec<_> = seconds.chain(finish).collect();
    format!(
        "{:.1} km, {}",
        route.distance_meters / 1_000.,
        points.join(", ")
    )
}

#[test]
fn home_projection_adds_the_way_home() {
    // The glider is 28.7 km from home. A descent of 500 m covers 20 km.
    let projection = solve_with_home(leg(0, 50., 20), 500.);
    let routes = [
        projection.free_distance_5_turnpoints,
        projection.free_distance_3_turnpoints,
    ];
    insta::assert_snapshot!(
        format!(
            "level: {:.1} km\n{}\n{}",
            projection.level_distance_meters / 1_000.,
            describe_projected(&routes[0]),
            describe_projected(&routes[1]),
        ),
        @r"
    level: 8.7 km
    57.4 km, 0, 420, 840, 1200, 50.000 6.000
    57.4 km, 0, 420, 840, 1200, 50.000 6.000
    "
    );
}

#[test]
fn home_projection_uses_only_the_section_after_a_jump() {
    let samples = leg(0, 50., 20).chain(leg(21, 50.5, 5));
    assert_eq!(
        solve_with_home(samples, 500.),
        solve_with_home(leg(21, 50.5, 5), 500.)
    );
}

#[test]
fn closing_projection_gives_the_way_back_to_the_start() {
    let mut samples: Vec<_> = leg(0, 50., 20).collect();
    samples.extend((1..20).map(|step| {
        let latitude_degrees = 50. + f64::from(step) * 0.0126;
        let longitude_degrees = 6.4 - f64::from(step) * 0.0105;
        sample(
            (20 + i64::from(step)) * 60,
            latitude_degrees,
            longitude_degrees,
        )
    }));
    let result = solve(samples);
    let describe = |route: Option<ClosingRoute>| {
        let route = assert_some!(route);
        let seconds = |point: &ContestRoutePoint| (point.unix_milliseconds - UTC) / 1_000;
        format!(
            "{:.1} km, start at {} s, turnpoints at {:?} s, {:.1} km at {:.0}°, finish above {:.0} m",
            route.distance_meters / 1_000.,
            seconds(&route.start),
            route.turnpoints.iter().map(seconds).collect::<Vec<_>>(),
            route.distance_to_start_meters / 1_000.,
            route.bearing_to_start_degrees,
            route.min_finish_altitude_msl_meters,
        )
    };
    let routes = [result.closing_triangle, result.closing_out_and_return].map(describe);
    insta::assert_snapshot!(routes.join("\n"), @r"
    89.1 km, start at 0 s, turnpoints at [0, 1200, 2340] s, 30.2 km at 208°, finish above 0 m
    60.5 km, start at 0 s, turnpoints at [2340] s, 30.2 km at 208°, finish above 0 m
    ");
}

#[test]
fn completed_closed_route_has_no_closing_projection() {
    let back = leg(0, 50., 20).collect::<Vec<_>>().into_iter().rev();
    let back = back.enumerate().skip(1).map(|(index, sample)| Sample {
        utc: UtcInstant::from_unix_milliseconds(UTC + (20 + index as i64) * 60_000),
        ..sample
    });
    let result = solve(leg(0, 50., 20).chain(back));
    assert_none!(result.closing_out_and_return);
}

mod home_glide {
    use super::*;
    use crate::{Core, Fix, GetGlideSnapshot, GlideSnapshot, InternalGps};
    use crate::{SettingsSnapshot, Timestamp};
    use updraft_units::EllipsoidAltitude;

    fn snapshot() -> GlideSnapshot {
        let mut core = Core::new(SettingsSnapshot::default());
        let at = Timestamp::from_millis(0);
        let fix = Fix {
            position: updraft_geo::LatLon::from_degrees(50., 7.),
            altitude_ellipsoid: Some(EllipsoidAltitude::new(Length::from_meters(1_048.))),
            track: None,
            ground_speed: None,
            fix_time: None,
        };
        core.apply(InternalGps::new(fix), at);
        core.apply(GetGlideSnapshot, at).response
    }

    fn arrival_altitude(home: Option<HomeGlide>) -> f64 {
        assert_some!(home).arrival_altitude.into_inner().as_meters()
    }

    #[test]
    fn arrival_altitude_is_the_terrain_elevation_plus_the_reserve() {
        let home = HomeGlide::new(&snapshot(), &sample(0, 50., 6.), Some(300.));
        assert_eq!(arrival_altitude(home), 500.);
        assert_eq!(assert_some!(home).position, sample(0, 50., 6.).position);
    }

    #[test]
    fn altitude_of_the_home_fix_replaces_missing_terrain() {
        let home = HomeGlide::new(&snapshot(), &sample(0, 50., 6.), None);
        assert_eq!(arrival_altitude(home), 1_200.);
    }

    #[test]
    fn missing_input_gives_no_way_home() {
        let no_altitude = Sample {
            altitude_msl: None,
            ..sample(0, 50., 6.)
        };
        assert_none!(HomeGlide::new(&snapshot(), &no_altitude, None));

        let no_polar = GlideSnapshot {
            polar: None,
            ..snapshot()
        };
        assert_none!(HomeGlide::new(&no_polar, &sample(0, 50., 6.), Some(300.)));
    }
}
