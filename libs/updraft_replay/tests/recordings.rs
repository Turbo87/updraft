//! Loads the recorded files in `testdata/`.

use claims::assert_ok;
use time::UtcDateTime;
use updraft_replay::{Replay, ReplayEvent};

#[test]
fn loads_the_flarm_nmea_recording() {
    let recording = include_bytes!("../../../testdata/flight_1.nmea");
    let replay = assert_ok!(Replay::from_nmea(
        recording.to_vec(),
        UtcDateTime::UNIX_EPOCH.date()
    ));
    insta::assert_snapshot!(summary(&replay));
}

#[test]
fn loads_the_wave_igc_recording() {
    let recording = include_bytes!("../../../testdata/weglide_1015312.igc");
    let replay = assert_ok!(Replay::from_igc(&recording[..]));
    insta::assert_snapshot!(summary(&replay));
}

/// The size of the replay with its first, middle, and last event.
fn summary(replay: &Replay) -> String {
    let events = replay.events();
    let samples = [0, events.len() / 2, events.len() - 1].map(|index| event_text(&events[index]));
    format!(
        "start: {}\nduration: {:?}\nevents: {}\nwarnings: {:?}\n\n{}",
        replay.start(),
        replay.duration(),
        events.len(),
        replay.warnings(),
        samples.join("\n")
    )
}

fn event_text(event: &ReplayEvent) -> String {
    let payload = String::from_utf8_lossy(event.payload()).replace('\r', "");
    format!("at {:?}\n{payload}", event.at())
}
