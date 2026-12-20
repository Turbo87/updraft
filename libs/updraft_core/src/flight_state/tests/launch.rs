use super::*;

impl Track {
    /// Returns one line for each change of the launch or the release.
    fn launches(&self) -> String {
        self.changes_of(describe_launch)
    }

    /// Stands for 60 s and takes off behind a tow plane at 72 s.
    fn aerotow(self, seconds: f64) -> Self {
        self.parked(60.).fly(12., (0., 36.), 0.).tow(seconds)
    }

    fn tow(self, seconds: f64) -> Self {
        self.fly(seconds, (36., 36.), 2.5)
    }

    /// Slows down and glides after the release.
    fn glide(self, seconds: f64) -> Self {
        self.fly(5., (36., 27.), 0.)
            .fly(seconds - 5., (27., 27.), -0.8)
    }
}

fn describe_launch(state: &FlightState) -> String {
    let launch = state.launch_in_progress.map(|launch| {
        let value = if launch.value { "launch" } else { "free" };
        let status = format!("{:?}", launch.status).to_lowercase();
        format!("{status} {value} since {}", seconds(launch.since))
    });
    let mut parts = vec![launch.unwrap_or_else(|| "unknown".to_owned())];
    parts.extend(state.release.map(|it| format!("release {}", seconds(it))));
    parts.join(", ")
}

/// Releases at 372 s.
fn aerotow_and_glide(interval: f64) -> Track {
    Track::new(interval).aerotow(300.).glide(120.)
}

#[test]
fn glide_after_an_aerotow_shows_the_release() {
    insta::assert_snapshot!(aerotow_and_glide(1.).launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s
    387 s: provisional free since 378 s
    393 s: confirmed free since 378 s, release 378 s
    ");
}

#[test]
fn fix_interval_changes_the_release_only_slightly() {
    let intervals = [0.1, 0.2, 0.5, 2., 4., 10.];
    let results = intervals.map(|it| format!("{it} s:\n{}", aerotow_and_glide(it).launches()));
    insta::assert_snapshot!(results.join("\n\n"), @"
    0.1 s:
    0.1 s: unknown
    73.9 s: confirmed launch since 68.5 s
    387.1 s: provisional free since 378.1 s
    393.4 s: confirmed free since 378.1 s, release 378.1 s

    0.2 s:
    0.2 s: unknown
    73.2 s: confirmed launch since 68.2 s
    386.2 s: provisional free since 377.2 s
    392.2 s: confirmed free since 377.2 s, release 377.2 s

    0.5 s:
    0.5 s: unknown
    73.5 s: confirmed launch since 67.5 s
    386.5 s: provisional free since 377.5 s
    392.5 s: confirmed free since 377.5 s, release 377.5 s

    2 s:
    2 s: unknown
    74 s: confirmed launch since 68 s
    388 s: provisional free since 378 s
    394 s: confirmed free since 378 s, release 378 s

    4 s:
    4 s: unknown
    72 s: confirmed launch since 72 s
    388 s: provisional free since 376 s
    392 s: confirmed free since 376 s, release 376 s

    10 s:
    10 s: unknown
    80 s: confirmed launch since 70 s
    390 s: provisional free since 370 s
    400 s: confirmed free since 370 s, release 370 s
    ");
}

#[test]
fn release_into_a_thermal_needs_no_height_loss() {
    let mut track = Track::new(1.).aerotow(300.).fly(5., (36., 27.), 1.5);
    track.turn_rate = 14.;
    let track = track.fly(120., (27., 27.), 2.);
    insta::assert_snapshot!(track.launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s
    388 s: provisional free since 379 s
    394 s: confirmed free since 379 s, release 379 s
    ");
}

#[test]
fn wide_circles_and_a_weak_climb_do_not_end_an_aerotow() {
    let mut track = Track::new(1.).aerotow(100.).fly(15., (36., 36.), 0.5);
    track.turn_rate = 4.;
    let track = track.tow(180.);
    insta::assert_snapshot!(track.launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s
    ");
}

#[test]
fn repeated_positions_do_not_end_a_launch() {
    let intervals = [1., 10.];
    let track = |it| Track::new(it).aerotow(120.).frozen(20., 2.5).tow(60.);
    let results = intervals.map(|it| format!("{it} s:\n{}", track(it).launches()));
    insta::assert_snapshot!(results.join("\n\n"), @"
    1 s:
    1 s: unknown
    73 s: confirmed launch since 68 s

    10 s:
    10 s: unknown
    80 s: confirmed launch since 70 s
    ");
}

#[test]
fn positions_that_repeat_for_a_long_time_hide_the_release() {
    let track = Track::new(1.).aerotow(120.).frozen(400., 1.);
    let track = track.tow(60.).glide(120.);
    insta::assert_snapshot!(track.launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s
    223 s: unknown
    ");
}

#[test]
fn gap_in_the_launch_hides_the_release() {
    let track = Track::new(1.).aerotow(120.).gap(60.).tow(60.).glide(120.);
    insta::assert_snapshot!(track.launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s
    253 s: unknown
    ");
}

#[test]
fn gap_at_the_takeoff_hides_the_launch() {
    let track = Track::new(1.).parked(60.).gap(300.).tow(200.).glide(120.);
    insta::assert_snapshot!(track.launches(), @"1 s: unknown");
}

#[test]
fn start_in_the_air_has_no_launch() {
    let track = Track::new(1.).tow(200.).glide(120.);
    insta::assert_snapshot!(track.launches(), @"1 s: unknown");
}

#[test]
fn landing_keeps_the_release_until_the_next_takeoff() {
    let flight = |track: Track| track.aerotow(200.).glide(120.).landing().parked(90.);
    let track = flight(flight(Track::new(1.)));
    insta::assert_snapshot!(track.launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s
    287 s: provisional free since 278 s
    293 s: confirmed free since 278 s, release 278 s
    482 s: unknown, release 278 s
    635 s: confirmed launch since 630 s
    849 s: provisional free since 840 s
    855 s: confirmed free since 840 s, release 840 s
    1044 s: unknown, release 840 s
    ");
}
