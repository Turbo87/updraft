use super::*;

impl Track {
    /// Returns one line for each change of the launch or the release.
    pub fn launches(&self) -> String {
        self.changes_of(describe_launch)
    }

    /// Returns one line for each change of the starts of the engine runs in a self-launch.
    fn self_launch_runs(&self) -> String {
        self.detection_changes(|detection| {
            let runs = detection.engine_runs().iter();
            let runs = runs.filter(|run| run.is_self_launch);
            let starts = runs.map(|run| seconds(run.start.utc.unix_milliseconds()));
            starts.collect::<Vec<_>>().join(", ")
        })
    }

    /// Stands for 60 s and takes off behind a tow plane at 72 s.
    pub fn aerotow(self, seconds: f64) -> Self {
        self.parked(60.).fly(12., (0., 36.), 0.).tow(seconds)
    }

    pub fn tow(self, seconds: f64) -> Self {
        self.fly(seconds, (36., 36.), 2.5)
    }

    /// Slows down and glides after the release.
    pub fn glide(self, seconds: f64) -> Self {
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
    parts.extend(state.launch_method.map(|method| {
        let status = format!("{:?}", method.status).to_lowercase();
        format!("{status} {:?}", method.value)
    }));
    parts.extend(state.release.map(|it| format!("release {}", seconds(it))));
    parts.join(", ")
}

/// Stands for 60 s, is in the air at 63 s, and releases at 98 s.
fn winch_launch(interval: f64) -> Track {
    Track::new(interval)
        .parked(60.)
        .fly(4., (0., 28.), 0.)
        .fly(34., (28., 22.), 11.)
        .glide(120.)
}

#[test]
fn winch_launch_ends_when_the_climb_stops() {
    let intervals = [0.1, 1., 4., 10.];
    let results = intervals.map(|it| format!("{it} s:\n{}", winch_launch(it).launches()));
    insta::assert_snapshot!(results.join("\n\n"), @"
    0.1 s:
    0.1 s: unknown
    71.2 s: confirmed launch since 64.9 s, provisional Aerotow
    73.9 s: confirmed launch since 64.9 s, confirmed Winch
    102.7 s: confirmed free since 97.3 s, confirmed Winch, release 97.3 s

    1 s:
    1 s: unknown
    71 s: confirmed launch since 65 s, provisional Aerotow
    74 s: confirmed launch since 65 s, confirmed Winch
    103 s: confirmed free since 98 s, confirmed Winch, release 98 s

    4 s:
    4 s: unknown
    72 s: confirmed launch since 68 s, provisional Aerotow
    76 s: confirmed launch since 68 s, confirmed Winch
    108 s: confirmed free since 100 s, confirmed Winch, release 100 s

    10 s:
    10 s: unknown
    80 s: confirmed launch since 70 s, provisional Aerotow
    90 s: confirmed launch since 70 s, confirmed Winch
    100 s: confirmed free since 90 s, confirmed Winch, release 90 s
    ");
}

#[test]
fn late_winch_climb_withdraws_a_provisional_release() {
    let track = Track::new(1.).aerotow(50.).glide(16.);
    let track = track.fly(18., (25., 25.), 12.).glide(60.);
    insta::assert_snapshot!(track.launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s, provisional Aerotow
    137 s: provisional free since 128 s, provisional Aerotow
    147 s: confirmed launch since 68 s, confirmed Winch
    161 s: confirmed free since 156 s, confirmed Winch, release 156 s
    ");
}

#[test]
fn gap_keeps_a_confirmed_launch_method() {
    let track = |seconds| Track::new(1.).aerotow(seconds).gap(60.).glide(120.);
    let results = [30., 120.].map(|it| format!("{it} s of tow:\n{}", track(it).launches()));
    insta::assert_snapshot!(results.join("\n\n"), @"
    30 s of tow:
    1 s: unknown
    73 s: confirmed launch since 68 s, provisional Aerotow
    163 s: unknown

    120 s of tow:
    1 s: unknown
    73 s: confirmed launch since 68 s, provisional Aerotow
    158 s: confirmed launch since 68 s, confirmed Aerotow
    253 s: unknown, confirmed Aerotow
    ");
}

#[test]
fn landing_shortly_after_the_takeoff_leaves_the_method_unknown() {
    let track = Track::new(1.).aerotow(15.);
    let track = track.fly(10., (25., 25.), -3.).fly(8., (22., 0.), 0.);
    insta::assert_snapshot!(track.parked(90.).launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s, provisional Aerotow
    117 s: unknown
    ");
}

/// Releases at 372 s.
fn aerotow_and_glide(interval: f64) -> Track {
    Track::new(interval).aerotow(300.).glide(120.)
}

#[test]
fn glide_after_an_aerotow_shows_the_release() {
    insta::assert_snapshot!(aerotow_and_glide(1.).launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s, provisional Aerotow
    158 s: confirmed launch since 68 s, confirmed Aerotow
    387 s: provisional free since 378 s, confirmed Aerotow
    393 s: confirmed free since 378 s, confirmed Aerotow, release 378 s
    ");
}

#[test]
fn fix_interval_changes_the_release_only_slightly() {
    let intervals = [0.1, 0.2, 0.5, 2., 4., 10.];
    let results = intervals.map(|it| format!("{it} s:\n{}", aerotow_and_glide(it).launches()));
    insta::assert_snapshot!(results.join("\n\n"), @"
    0.1 s:
    0.1 s: unknown
    73.9 s: confirmed launch since 68.5 s, provisional Aerotow
    158.5 s: confirmed launch since 68.5 s, confirmed Aerotow
    387.1 s: provisional free since 378.1 s, confirmed Aerotow
    393.4 s: confirmed free since 378.1 s, confirmed Aerotow, release 378.1 s

    0.2 s:
    0.2 s: unknown
    73.2 s: confirmed launch since 68.2 s, provisional Aerotow
    158.2 s: confirmed launch since 68.2 s, confirmed Aerotow
    386.2 s: provisional free since 377.2 s, confirmed Aerotow
    392.2 s: confirmed free since 377.2 s, confirmed Aerotow, release 377.2 s

    0.5 s:
    0.5 s: unknown
    73.5 s: confirmed launch since 67.5 s, provisional Aerotow
    157.5 s: confirmed launch since 67.5 s, confirmed Aerotow
    386.5 s: provisional free since 377.5 s, confirmed Aerotow
    392.5 s: confirmed free since 377.5 s, confirmed Aerotow, release 377.5 s

    2 s:
    2 s: unknown
    74 s: confirmed launch since 68 s, provisional Aerotow
    158 s: confirmed launch since 68 s, confirmed Aerotow
    388 s: provisional free since 378 s, confirmed Aerotow
    394 s: confirmed free since 378 s, confirmed Aerotow, release 378 s

    4 s:
    4 s: unknown
    72 s: confirmed launch since 72 s, provisional Aerotow
    164 s: confirmed launch since 72 s, confirmed Aerotow
    388 s: provisional free since 376 s, confirmed Aerotow
    392 s: confirmed free since 376 s, confirmed Aerotow, release 376 s

    10 s:
    10 s: unknown
    80 s: confirmed launch since 70 s, provisional Aerotow
    160 s: confirmed launch since 70 s, confirmed Aerotow
    390 s: provisional free since 370 s, confirmed Aerotow
    400 s: confirmed free since 370 s, confirmed Aerotow, release 370 s
    ");
}

#[test]
fn release_into_a_thermal_needs_no_height_loss() {
    let mut track = Track::new(1.).aerotow(300.).fly(5., (36., 27.), 1.5);
    track.turn_rate = 14.;
    let track = track.fly(120., (27., 27.), 2.);
    insta::assert_snapshot!(track.launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s, provisional Aerotow
    158 s: confirmed launch since 68 s, confirmed Aerotow
    388 s: provisional free since 379 s, confirmed Aerotow
    394 s: confirmed free since 379 s, confirmed Aerotow, release 379 s
    ");
}

#[test]
fn wide_circles_and_a_weak_climb_do_not_end_an_aerotow() {
    let mut track = Track::new(1.).aerotow(100.).fly(15., (36., 36.), 0.5);
    track.turn_rate = 4.;
    let track = track.tow(180.);
    insta::assert_snapshot!(track.launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s, provisional Aerotow
    158 s: confirmed launch since 68 s, confirmed Aerotow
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
    73 s: confirmed launch since 68 s, provisional Aerotow
    158 s: confirmed launch since 68 s, confirmed Aerotow

    10 s:
    10 s: unknown
    80 s: confirmed launch since 70 s, provisional Aerotow
    160 s: confirmed launch since 70 s, confirmed Aerotow
    ");
}

#[test]
fn positions_that_repeat_for_a_long_time_hide_the_release() {
    let track = Track::new(1.).aerotow(120.).frozen(400., 1.);
    let track = track.tow(60.).glide(120.);
    insta::assert_snapshot!(track.launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s, provisional Aerotow
    158 s: confirmed launch since 68 s, confirmed Aerotow
    223 s: unknown, confirmed Aerotow
    ");
}

#[test]
fn gap_in_the_launch_hides_the_release() {
    let track = Track::new(1.).aerotow(120.).gap(60.).tow(60.).glide(120.);
    insta::assert_snapshot!(track.launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s, provisional Aerotow
    158 s: confirmed launch since 68 s, confirmed Aerotow
    253 s: unknown, confirmed Aerotow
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
    73 s: confirmed launch since 68 s, provisional Aerotow
    158 s: confirmed launch since 68 s, confirmed Aerotow
    287 s: provisional free since 278 s, confirmed Aerotow
    293 s: confirmed free since 278 s, confirmed Aerotow, release 278 s
    482 s: unknown, confirmed Aerotow, release 278 s
    635 s: confirmed launch since 630 s, provisional Aerotow
    720 s: confirmed launch since 630 s, confirmed Aerotow
    849 s: provisional free since 840 s, confirmed Aerotow
    855 s: confirmed free since 840 s, confirmed Aerotow, release 840 s
    1044 s: unknown, confirmed Aerotow, release 840 s
    ");
}

/// Runs the engine from the start, is in the air at 70 s, and circles from 172 s. The engine stops at
/// 372 s.
fn self_launch(interval: f64) -> Track {
    let track = Track::new(interval).noise(999).parked(60.);
    let mut track = track.fly(12., (0., 27.), 0.).climb(100.);
    track.turn_rate = 12.;
    let mut track = track.climb(200.).noise(20);
    track.turn_rate = 0.;
    track
}

#[test]
fn release_after_a_self_launch_with_circles() {
    let track = self_launch(1.).glide(120.);
    insta::assert_snapshot!(track.launches(), @"
    1 s: unknown
    74 s: confirmed launch since 70 s, provisional SelfLaunch
    75 s: confirmed launch since 70 s, confirmed SelfLaunch
    380 s: confirmed free since 372 s, confirmed SelfLaunch, release 372 s
    ");
}

#[test]
fn fix_interval_changes_the_release_of_a_self_launch_only_slightly() {
    let track = |it| self_launch(it).glide(120.);
    let results = [5., 10.].map(|it| format!("{it} s:\n{}", track(it).launches()));
    insta::assert_snapshot!(results.join("\n\n"), @"
    5 s:
    5 s: unknown
    80 s: confirmed launch since 70 s, provisional SelfLaunch
    85 s: confirmed launch since 70 s, confirmed SelfLaunch
    380 s: confirmed free since 370 s, confirmed SelfLaunch, release 370 s

    10 s:
    10 s: unknown
    80 s: confirmed launch since 80 s, provisional SelfLaunch
    90 s: confirmed launch since 80 s, confirmed SelfLaunch
    390 s: confirmed free since 370 s, confirmed SelfLaunch, release 370 s
    ");
}

#[test]
fn engine_restart_continues_a_self_launch() {
    let track = self_launch(1.).climb(20.).noise(999).climb(60.);
    insta::assert_snapshot!(track.noise(20).glide(120.).launches(), @"
    1 s: unknown
    74 s: confirmed launch since 70 s, provisional SelfLaunch
    75 s: confirmed launch since 70 s, confirmed SelfLaunch
    380 s: provisional free since 372 s, confirmed SelfLaunch
    393 s: confirmed launch since 70 s, confirmed SelfLaunch
    460 s: confirmed free since 452 s, confirmed SelfLaunch, release 452 s
    ");
}

#[test]
fn quiet_engine_at_less_power_continues_a_self_launch() {
    let track = Track::new(1.).noise(999).aerotow(60.).noise(150).tow(240.);
    insta::assert_snapshot!(track.noise(5).glide(120.).launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s, provisional SelfLaunch
    74 s: confirmed launch since 68 s, confirmed SelfLaunch
    380 s: confirmed free since 372 s, confirmed SelfLaunch, release 372 s
    ");
}

#[test]
fn noisy_cockpit_after_the_engine_stop_does_not_hide_the_release() {
    let track = Track::new(1.).noise(999).aerotow(300.).noise(150);
    insta::assert_snapshot!(track.glide(120.).launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s, provisional SelfLaunch
    74 s: confirmed launch since 68 s, confirmed SelfLaunch
    387 s: provisional free since 379 s, confirmed SelfLaunch
    393 s: confirmed free since 379 s, confirmed SelfLaunch, release 379 s
    ");
}

#[test]
fn climb_after_the_engine_stop_delays_only_the_confirmation() {
    insta::assert_snapshot!(self_launch(1.).climb(120.).launches(), @"
    1 s: unknown
    74 s: confirmed launch since 70 s, provisional SelfLaunch
    75 s: confirmed launch since 70 s, confirmed SelfLaunch
    380 s: provisional free since 372 s, confirmed SelfLaunch
    432 s: confirmed free since 372 s, confirmed SelfLaunch, release 372 s
    ");
}

#[test]
fn engine_run_after_the_release_does_not_change_it() {
    let track = self_launch(1.).glide(60.).noise(999).climb(60.);
    insta::assert_snapshot!(track.noise(20).glide(120.).launches(), @"
    1 s: unknown
    74 s: confirmed launch since 70 s, provisional SelfLaunch
    75 s: confirmed launch since 70 s, confirmed SelfLaunch
    380 s: confirmed free since 372 s, confirmed SelfLaunch, release 372 s
    ");
}

#[test]
fn only_engine_runs_before_the_release_belong_to_a_self_launch() {
    let track = self_launch(1.).climb(20.).noise(999).climb(60.);
    let track = track.noise(20).glide(120.).noise(999).climb(60.);
    insta::assert_snapshot!(track.self_launch_runs(), @"
    75 s: 1 s
    423 s: 1 s, 393 s
    ");

    let track = Track::new(1.).noise(20).aerotow(30.).noise(900).tow(270.);
    insta::assert_snapshot!(track.self_launch_runs(), @"");
}

#[test]
fn quiet_engine_can_reach_the_noise_level_shortly_after_the_takeoff() {
    let track = Track::new(1.)
        .noise(450)
        .parked(60.)
        .fly(12., (0., 27.), 0.);
    let track = track.noise(600).climb(200.).noise(20);
    insta::assert_snapshot!(track.glide(120.).launches(), @"
    1 s: unknown
    74 s: confirmed launch since 70 s, provisional Aerotow
    83 s: confirmed launch since 70 s, provisional SelfLaunch
    103 s: confirmed launch since 70 s, confirmed SelfLaunch
    280 s: confirmed free since 272 s, confirmed SelfLaunch, release 272 s
    ");
}

#[test]
fn engine_run_that_starts_after_the_takeoff_is_no_self_launch() {
    let track = Track::new(1.).noise(20).aerotow(30.).noise(900).tow(270.);
    insta::assert_snapshot!(track.glide(120.).launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s, provisional Aerotow
    158 s: confirmed launch since 68 s, confirmed Aerotow
    387 s: provisional free since 378 s, confirmed Aerotow
    393 s: confirmed free since 378 s, confirmed Aerotow, release 378 s
    ");
}

#[test]
fn short_noise_at_the_takeoff_is_no_self_launch() {
    let track = Track::new(1.).noise(20).parked(50.).noise(900).parked(10.);
    let track = track.fly(12., (0., 36.), 0.).tow(5.);
    insta::assert_snapshot!(track.noise(20).tow(295.).glide(120.).launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s, provisional SelfLaunch
    78 s: confirmed launch since 68 s, provisional Aerotow
    158 s: confirmed launch since 68 s, confirmed Aerotow
    387 s: provisional free since 378 s, confirmed Aerotow
    393 s: confirmed free since 378 s, confirmed Aerotow, release 378 s
    ");
}

#[test]
fn self_launch_without_further_noise_levels_ends_like_an_aerotow() {
    let track = Track::new(1.).noise(999).aerotow(200.).noise(None);
    insta::assert_snapshot!(track.tow(100.).glide(120.).launches(), @"
    1 s: unknown
    73 s: confirmed launch since 68 s, provisional SelfLaunch
    74 s: confirmed launch since 68 s, confirmed SelfLaunch
    387 s: provisional free since 378 s, confirmed SelfLaunch
    393 s: confirmed free since 378 s, confirmed SelfLaunch, release 378 s
    ");
}
