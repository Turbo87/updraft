use super::*;

impl Track {
    /// Returns one line for each change of the engine state.
    fn engine_runs(&self) -> String {
        self.changes_of(|state| {
            let Some(engine) = state.engine_running else {
                return "unknown".to_owned();
            };
            let value = if engine.value { "running" } else { "stopped" };
            let status = format!("{:?}", engine.status).to_lowercase();
            format!("{status} {value} since {}", seconds(engine.since))
        })
    }

    pub fn climb(self, seconds: f64) -> Self {
        self.fly(seconds, (28., 28.), 2.)
    }
}

/// Flies in silence until 60 s and runs the engine until 160 s.
fn engine_run(interval: f64) -> Track {
    let track = Track::new(interval).noise(20).straight(60.);
    track.noise(900).climb(100.).noise(20)
}

#[test]
fn lasting_noise_shows_an_engine_run() {
    let intervals = [1., 5., 10.];
    let track = |it| engine_run(it).straight(60.);
    let results = intervals.map(|it| format!("{it} s:\n{}", track(it).engine_runs()));
    insta::assert_snapshot!(results.join("\n\n"), @"
    1 s:
    1 s: unknown
    71 s: provisional running since 61 s
    91 s: confirmed running since 61 s
    168 s: confirmed stopped since 160 s

    5 s:
    5 s: unknown
    75 s: provisional running since 65 s
    95 s: confirmed running since 65 s
    170 s: confirmed stopped since 160 s

    10 s:
    10 s: unknown
    80 s: provisional running since 70 s
    100 s: confirmed running since 70 s
    180 s: confirmed stopped since 160 s
    ");
}

#[test]
fn short_noise_shows_only_a_provisional_run() {
    let short = |track: Track| track.noise(900).climb(20.).noise(20).straight(60.);
    let track = short(Track::new(1.)).noise(900).climb(60.);
    let track = short(track.noise(20).straight(60.));
    insta::assert_snapshot!(track.engine_runs(), @"
    1 s: unknown
    11 s: provisional running since 1 s
    21 s: unknown
    91 s: provisional running since 81 s
    111 s: confirmed running since 81 s
    148 s: confirmed stopped since 140 s
    211 s: provisional running since 201 s
    221 s: confirmed stopped since 140 s
    ");
}

#[test]
fn noise_in_a_fast_glide_is_no_engine_run() {
    let track = Track::new(1.).noise(20).straight(60.);
    let track = track.noise(900).fly(200., (50., 50.), -1.5);
    insta::assert_snapshot!(track.engine_runs(), @"1 s: unknown");
}

#[test]
fn silence_alone_does_not_show_a_stopped_engine() {
    let results = [0, 10].map(|it| Track::new(1.).noise(it).climb(300.).engine_runs());
    insta::assert_snapshot!(results.join("\n\n"), @"
    1 s: unknown

    1 s: unknown
    ");
}

#[test]
fn noise_from_the_first_fix_shows_an_engine_run() {
    let track = Track::new(1.).noise(999).climb(100.);
    insta::assert_snapshot!(track.engine_runs(), @"
    1 s: unknown
    11 s: provisional running since 1 s
    31 s: confirmed running since 1 s
    ");
}

#[test]
fn run_continues_through_quiet_moments_and_missing_levels() {
    let track = engine_run(1.).climb(5.).noise(400).climb(20.);
    let track = track.noise(None).climb(25.).noise(900).climb(20.);
    insta::assert_snapshot!(track.engine_runs(), @"
    1 s: unknown
    71 s: provisional running since 61 s
    91 s: confirmed running since 61 s
    ");
}

#[test]
fn single_quiet_level_does_not_end_a_run() {
    let track = engine_run(10.).climb(10.).noise(900).climb(60.);
    insta::assert_snapshot!(track.engine_runs(), @"
    10 s: unknown
    80 s: provisional running since 70 s
    100 s: confirmed running since 70 s
    ");
}

#[test]
fn state_is_unknown_after_a_gap() {
    let results = [
        engine_run(1.).gap(40.).straight(60.),
        engine_run(1.).noise(None).straight(60.),
        engine_run(1.).straight(20.).noise(None).straight(60.),
    ];
    let results = results.map(|track| track.engine_runs());
    insta::assert_snapshot!(results.join("\n\n"), @"
    1 s: unknown
    71 s: provisional running since 61 s
    91 s: confirmed running since 61 s
    201 s: unknown

    1 s: unknown
    71 s: provisional running since 61 s
    91 s: confirmed running since 61 s
    191 s: unknown

    1 s: unknown
    71 s: provisional running since 61 s
    91 s: confirmed running since 61 s
    168 s: confirmed stopped since 160 s
    211 s: unknown
    ");
}
