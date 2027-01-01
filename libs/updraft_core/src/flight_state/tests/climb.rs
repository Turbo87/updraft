use super::*;

impl Track {
    /// Circles to the right in 30 s for each circle.
    fn circle(mut self, seconds: f64, climb: f64) -> Self {
        self.turn_rate = 12.;
        self = self.fly(seconds, (28., 28.), climb);
        self.turn_rate = 0.;
        self
    }

    /// Returns one line for each change of the climbs.
    fn climbs(&self) -> String {
        self.detection_changes(|detection| {
            let climbs = detection.climbs().iter().map(|climb| {
                let [start, end] = [climb.start, climb.end].map(|utc| utc.unix_milliseconds());
                format!(
                    "{} to {}: {:.0} m",
                    seconds(start),
                    seconds(end),
                    climb.gain()
                )
            });
            climbs.collect::<Vec<_>>().join(", ")
        })
    }
}

#[test]
fn climb_shows_after_the_end_of_the_circling() {
    let intervals = [0.1, 1., 4., 10.];
    let results = intervals.map(|interval| {
        let track = Track::new(interval).straight(100.);
        let track = track.circle(300., 2.).straight(100.);
        format!("{interval} s:\n{}", track.climbs())
    });
    insta::assert_snapshot!(results.join("\n\n"), @"
    0.1 s:
    415 s: 100 s to 399.7 s: 599 m

    1 s:
    415 s: 100 s to 399 s: 598 m

    4 s:
    416 s: 96 s to 400 s: 600 m

    10 s:
    420 s: 90 s to 410 s: 600 m
    ");
}

#[test]
fn short_break_continues_the_climb() {
    let climbs = |seconds| {
        let track = Track::new(1.).straight(100.).circle(120., 2.);
        track
            .straight(seconds)
            .circle(120., 1.)
            .straight(100.)
            .climbs()
    };
    insta::assert_snapshot!(climbs(30.), @"
    235 s: 100 s to 219 s: 238 m
    385 s: 100 s to 369 s: 359 m
    ");
    insta::assert_snapshot!(climbs(60.), @"
    235 s: 100 s to 219 s: 238 m
    415 s: 100 s to 219 s: 238 m, 280 s to 399 s: 119 m
    ");
}

#[test]
fn change_of_the_side_continues_the_climb() {
    let track = Track::new(1.).straight(100.).circle(120., 2.);
    let track = track.turn(-720., 12.).straight(100.);
    insta::assert_snapshot!(track.climbs(), @"295 s: 100 s to 279 s: 240 m");
}

#[test]
fn climb_ends_before_a_gap() {
    let track = Track::new(1.).straight(100.).circle(120., 2.);
    insta::assert_snapshot!(track.gap(60.).straight(100.).climbs(), @"281 s: 100 s to 220 s: 240 m");
}

/// Circles behind the tow plane from 172 s to 292 s.
fn circling_tow() -> Track {
    let mut track = Track::new(1.).aerotow(100.);
    track.turn_rate = 6.;
    track = track.tow(120.);
    track.turn_rate = 0.;
    track
}

#[test]
fn circles_of_a_tow_are_no_climb() {
    insta::assert_snapshot!(circling_tow().tow(60.).glide(300.).climbs(), @"");
}

#[test]
fn climb_in_the_circle_of_the_release_starts_at_the_release() {
    let track = circling_tow().circle(200., 1.5).straight(100.);
    insta::assert_snapshot!(track.launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s, provisional Aerotow
    158 s: confirmed launch since 68 s, confirmed Aerotow
    305 s: provisional free since 295 s, confirmed Aerotow
    311 s: confirmed free since 295 s, confirmed Aerotow, release 295 s
    ");
    insta::assert_snapshot!(track.climbs(), @"507 s: 295 s to 491 s: 294 m");
}

#[test]
fn new_flight_has_no_climbs_of_the_flight_before_it() {
    let flight = Track::new(1.).parked(10.).takeoff().circle(120., 2.);
    let track = flight
        .straight(60.)
        .landing()
        .parked(90.)
        .takeoff()
        .straight(60.);
    insta::assert_snapshot!(track.climbs(), @"
    217 s: 130 s to 201 s: 142 m
    446 s:
    ");
}
