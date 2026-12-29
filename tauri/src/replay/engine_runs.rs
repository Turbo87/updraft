//! Finds the engine runs of a complete file for the altitude graph.

use super::add_devices;
use super::player::{Player, PlayerData};
use super::timeline::Timeline;
use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;
use updraft_core::{
    Core, Effect, GetEngineRuns, Input, RecordedSample, Sample, SettingsSnapshot, StoredSample,
    Timestamp, UtcInstant, UtcTick,
};

/// A confirmed engine run in the file.
pub struct FileEngineRun {
    /// The fix UTC of the first sample, which identifies the run in the flight recording.
    pub id: UtcInstant,
    /// The replay positions of the start and the stop.
    pub positions: Range<Duration>,
}

/// Returns all confirmed engine runs in time order.
///
/// This plays the complete file in a temporary core. The core has no terrain elevations and does not
/// have the setup of the pilot, because the detection of engine runs does not use them.
pub fn engine_runs(timeline: &Arc<Timeline>) -> Vec<FileEngineRun> {
    let mut core = Core::new(SettingsSnapshot::default());
    let device_ids = add_devices(&mut core, timeline);
    let mut player = Player::new(String::new(), timeline.clone(), device_ids);
    player.seek(timeline.utc(timeline.duration()).unix_milliseconds());

    let mut search = Search::new(core);
    while let Some(step) = player.next_seek_step() {
        if let Some(utc) = step.utc {
            search.apply(UtcTick::new(utc), step.at);
        }
        for data in step.data {
            match data {
                PlayerData::Bytes(bytes) => search.apply(bytes, step.at),
                PlayerData::InternalGps(fix) => search.apply(fix, step.at),
            }
        }
    }
    search.finish_recording(player.now());
    search.runs
}

/// Records a flight like the driver and collects its engine runs.
struct Search {
    core: Core,
    /// The replay position of each sample in the current flight recording. The fix UTC can differ
    /// from the clock of the replay.
    positions: BTreeMap<UtcInstant, Duration>,
    /// The replay position of the newest sample.
    newest: Duration,
    /// The engine runs of the finished flight recordings.
    runs: Vec<FileEngineRun>,
}

impl Search {
    fn new(core: Core) -> Self {
        Self {
            core,
            positions: BTreeMap::new(),
            newest: Duration::ZERO,
            runs: Vec::new(),
        }
    }

    fn apply(&mut self, input: impl Input, at: Timestamp) {
        for effect in self.core.apply(input, at).effects {
            match effect {
                Effect::StartRecording(sample) => {
                    self.finish_recording(at);
                    self.record(sample, true, at);
                }
                Effect::RecordSample(sample) => self.record(sample, false, at),
                _ => {}
            }
        }
    }

    fn record(&mut self, sample: Sample, starts_recording: bool, at: Timestamp) {
        self.newest = Duration::from_millis(at.as_millis());
        self.positions.insert(sample.utc, self.newest);
        let stored = StoredSample {
            sample,
            terrain_elevation_meters: None,
        };
        let recorded = RecordedSample {
            stored,
            starts_recording,
        };
        self.core.apply(recorded, at);
    }

    /// Takes the engine runs of the current recording, because the core drops them when a new one
    /// starts. A run without a stop ends at the newest sample.
    fn finish_recording(&mut self, at: Timestamp) {
        for run in self.core.apply(GetEngineRuns, at).response {
            let stop = run
                .stop
                .map_or(self.newest, |stop| self.positions[&stop.utc]);
            let id = run.start.utc;
            let positions = self.positions[&id]..stop;
            self.runs.push(FileEngineRun { id, positions });
        }
        self.positions.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::super::debug_recording::tests::{TCP_0, recording};
    use super::super::load;
    use super::*;
    use crate::file_picker::PickedFileBytes;
    use claims::assert_ok;
    use serde_json::{Value, json};

    /// 2026-01-01T12:00:00Z
    const START: i64 = 1_767_268_800_000;

    /// Returns a fix each 2 s in level flight, in seconds after 12:00:00 and with the engine noise
    /// level.
    fn fixes(
        seconds: Range<u32>,
        engine: Range<u32>,
        fix: impl Fn(u32, u32) -> String,
    ) -> Vec<(u32, String)> {
        let noise = |second| if engine.contains(&second) { 800 } else { 10 };
        let seconds = seconds.step_by(2);
        seconds.map(|it| (it, fix(it, noise(it)))).collect()
    }

    fn time_of_day(second: u32) -> String {
        let (hour, minute) = (12 + second / 3_600, second / 60 % 60);
        format!("{hour:02}{minute:02}{:02}", second % 60)
    }

    fn igc(parts: &[(Range<u32>, Range<u32>)]) -> String {
        let record = |second, noise| {
            let (time, longitude) = (time_of_day(second), 10_000 + second % 3_600);
            format!("B{time}5049380N006{longitude}EA0100001000{noise:03}\r\n")
        };
        let parts = parts.iter().cloned();
        let records = parts.flat_map(|(seconds, engine)| fixes(seconds, engine, record));
        let records: String = records.map(|(_, record)| record).collect();
        format!("AXXXABC\r\nHFDTEDATE:010126,01\r\nI013638ENL\r\n{records}")
    }

    /// Returns the ID, the start, and the stop of the engine runs in the profile, in seconds after
    /// 12:00:00.
    fn loaded_runs(name: &str, contents: impl Into<Vec<u8>>) -> Vec<[f64; 3]> {
        let (_, profile) = assert_ok!(load(PickedFileBytes {
            display_name: Some(name.to_owned()),
            bytes: contents.into(),
        }));
        let seconds = |time: &Value| (time.as_i64().unwrap() - START) as f64 / 1_000.;
        let runs = json!(profile)["engineRuns"].as_array().unwrap().clone();
        let runs = runs.iter();
        runs.map(|run| ["id", "start", "stop"].map(|field| seconds(&run[field])))
            .collect()
    }

    #[test]
    fn file_has_all_confirmed_runs() {
        let flight = igc(&[
            (0..300, 60..120),
            (300..400, 320..330),
            (400..700, 500..560),
        ]);

        let expected = [[60., 60., 118.], [500., 500., 558.]];
        assert_eq!(loaded_runs("a.igc", flight), expected);
    }

    #[test]
    fn run_before_a_new_recording_stays_and_ends_at_its_last_fix() {
        let later = 4 * 3_600;
        let flight = igc(&[
            (0..200, 100..200),
            (later..later + 200, later + 100..later + 200),
        ]);

        let expected = [[100., 100., 198.], [14_500., 14_500., 14_598.]];
        assert_eq!(loaded_runs("a.igc", flight), expected);
    }

    #[test]
    fn run_in_a_debug_recording_is_at_the_time_of_its_data() {
        let sentences = |second, noise| {
            let (time, longitude) = (time_of_day(second), 10_000 + second);
            let longitude = f64::from(longitude) / 1_000.;
            format!(
                "$PCAID,N,1000,{noise:03},0\r\n\
                 $GPRMC,{time}.00,A,5049.380,N,006{longitude:06.3},E,45.0,90.0,010126,,,A\r\n\
                 $GPGGA,{time}.00,5049.380,N,006{longitude:06.3},E,1,08,1.0,1000.0,M,,M,,\r\n"
            )
        };
        // The GPS time jumps by 60 s, and the app receives the data without a pause.
        let before = fixes(0..60, 0..0, sentences);
        let after = fixes(120..300, 150..200, sentences);
        let after = after.into_iter().map(|(second, data)| (second - 60, data));
        let packets = before.into_iter().chain(after);
        let packets: Vec<_> = packets
            .map(|(second, data)| (0, u64::from(second) * 1_000, data))
            .collect();

        let file = recording(&[TCP_0], &packets);

        // The ID is the GPS time, because it identifies the run in the flight recording.
        assert_eq!(loaded_runs("a.pcapng.gz", file), [[150., 90., 138.]]);
    }
}
