//! Calculates the contest scores of the flight recording.

use crate::driver::DriverHandle;
use crate::flight_recording::{RecordingWrite, StoredRecording};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use updraft_core::{
    ContestCalculated, ContestScorer, GetGlideSnapshot, GetScoredFlight, HomeGlide, Sample,
    ScoredFlight, UtcInstant,
};

/// Runs the [`ContestScorer`] for the current flight recording.
pub struct ContestWorker {
    restored: Vec<Sample>,
    writes: mpsc::Receiver<RecordingWrite>,
    /// The number of writes sent so far that replace or delete the recording.
    ///
    /// During a calculation, the worker does not receive writes. It compares
    /// this number to stop the calculation for an old recording.
    replacements: Arc<AtomicU64>,
}

struct Recording {
    /// The UTC of the first sample.
    start: UtcInstant,
    scorer: ContestScorer,
}

impl Recording {
    fn new(sample: Sample) -> Self {
        let mut scorer = ContestScorer::default();
        scorer.push(sample);
        Self {
            start: sample.utc,
            scorer,
        }
    }
}

impl ContestWorker {
    /// Creates the worker for the recording that the shell read at startup.
    ///
    /// The returned function must receive each write to the recording, in
    /// order. It never waits for the calculation.
    pub fn new(stored: &StoredRecording) -> (Self, impl Fn(RecordingWrite) + Send + 'static) {
        let (sender, writes) = mpsc::channel();
        let replacements = Arc::new(AtomicU64::new(0));
        let worker = Self {
            restored: stored.samples.iter().map(|stored| stored.sample).collect(),
            writes,
            replacements: replacements.clone(),
        };
        let write = move |write| {
            match write {
                RecordingWrite::StartRecording(_) | RecordingWrite::DiscardRecording => {
                    replacements.fetch_add(1, Ordering::Relaxed);
                }
                RecordingWrite::RecordSample(_) | RecordingWrite::SetEngineRunRemoved { .. } => {}
            }
            let _ = sender.send(write);
        };
        (worker, write)
    }

    /// Starts a thread that sends each result to the core until the driver
    /// stops.
    ///
    /// Each calculation uses the start of the score, the takeoff, the engine runs, and the glide
    /// values that the core has at its start. Without a confirmed takeoff, the first sample with an
    /// altitude is the home. `elevation` looks up the terrain elevation at a sample in meters.
    ///
    /// # Errors
    ///
    /// Returns an error when the operating system cannot start the thread.
    pub fn start(
        self,
        driver: DriverHandle,
        elevation: impl Fn(&Sample) -> Option<f64> + Send + 'static,
    ) -> std::io::Result<()> {
        std::thread::Builder::new()
            .name("contest".to_owned())
            .spawn(move || {
                let prepare = |scorer: &mut ContestScorer| {
                    let flight = tauri::async_runtime::block_on(driver.send(GetScoredFlight));
                    let ScoredFlight {
                        takeoff,
                        start,
                        engine_runs,
                    } = flight.ok()?;
                    scorer.start_at(start);
                    scorer.split_at(engine_runs);
                    let home = &takeoff.or(scorer.first_sample().copied())?;
                    let glide = tauri::async_runtime::block_on(driver.send(GetGlideSnapshot));
                    HomeGlide::new(&glide.ok()?, home, elevation(home))
                };
                let is_running = || driver.is_running();
                self.run(prepare, is_running, |calculated| {
                    tauri::async_runtime::block_on(driver.send(calculated)).is_ok()
                });
            })?;
        Ok(())
    }

    /// Reports a result for the restored recording and then after new writes.
    ///
    /// `prepare` runs before each calculation. It sets the start of the score and the engine runs,
    /// and returns the way home.
    ///
    /// Each calculation includes all samples that are waiting. A write that
    /// replaces or deletes the recording stops the calculation, and so does
    /// `is_running` when it returns `false`. The function returns when the
    /// writes end or when `report` returns `false`.
    fn run(
        self,
        prepare: impl Fn(&mut ContestScorer) -> Option<HomeGlide>,
        is_running: impl Fn() -> bool,
        mut report: impl FnMut(ContestCalculated) -> bool,
    ) {
        let mut recording: Option<Recording> = None;
        for sample in self.restored {
            append(&mut recording, sample);
        }
        let mut handled_replacements = 0;
        loop {
            if let Some(Recording { start, scorer }) = &mut recording {
                let is_current = || {
                    is_running()
                        && self.replacements.load(Ordering::Relaxed) == handled_replacements
                };
                let home = prepare(scorer);
                if let Some(result) = scorer.solve_while(home, is_current)
                    && !report(ContestCalculated {
                        recording_start: *start,
                        result,
                    })
                {
                    return;
                }
            }
            let Ok(write) = self.writes.recv() else {
                return;
            };
            for write in std::iter::once(write).chain(self.writes.try_iter()) {
                match write {
                    RecordingWrite::StartRecording(stored) => {
                        recording = Some(Recording::new(stored.sample));
                        handled_replacements += 1;
                    }
                    RecordingWrite::RecordSample(stored) => append(&mut recording, stored.sample),
                    // The next calculation gets the engine runs from the core.
                    RecordingWrite::SetEngineRunRemoved { .. } => {}
                    RecordingWrite::DiscardRecording => {
                        recording = None;
                        handled_replacements += 1;
                    }
                }
            }
        }
    }
}

fn append(recording: &mut Option<Recording>, sample: Sample) {
    match recording {
        Some(recording) => recording.scorer.push(sample),
        None => *recording = Some(Recording::new(sample)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use updraft_core::StoredSample;
    use updraft_geo::LatLon;
    use updraft_units::{Length, MslAltitude};

    fn sample(second: i64) -> Sample {
        Sample {
            utc: UtcInstant::from_unix_milliseconds(second * 1_000),
            position: LatLon::from_degrees(50., 6. + second as f64 * 0.0005),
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

    fn stored_sample(second: i64) -> StoredSample {
        StoredSample {
            sample: sample(second),
            terrain_elevation_meters: None,
        }
    }

    /// A recording with samples from 0 s to 9 s.
    fn stored() -> StoredRecording {
        StoredRecording {
            samples: (0..10).map(stored_sample).collect(),
            stored_utc: None,
            removed_engine_runs: Default::default(),
        }
    }

    /// Queues the writes before the worker runs. Returns the recording start
    /// and the last fix of each result in seconds.
    fn results(stored: &StoredRecording, writes: Vec<RecordingWrite>) -> Vec<(i64, i64)> {
        let (worker, write) = ContestWorker::new(stored);
        writes.into_iter().for_each(&write);
        drop(write);
        let mut results = Vec::new();
        worker.run(
            |_| None,
            || true,
            |calculated| {
                let start = calculated.recording_start.unix_milliseconds();
                results.push((start / 1_000, calculated.result.last_fix / 1_000));
                true
            },
        );
        results
    }

    #[test]
    fn restored_recording_gives_a_result_without_a_new_sample() {
        assert_eq!(results(&stored(), vec![]), [(0, 9)]);
    }

    #[test]
    fn waiting_samples_share_one_calculation() {
        let writes = (10..20).map(|second| RecordingWrite::RecordSample(stored_sample(second)));
        assert_eq!(results(&stored(), writes.collect()), [(0, 9), (0, 19)]);
    }

    #[test]
    fn new_recording_stops_the_calculation_for_the_old_one() {
        let writes = vec![
            RecordingWrite::RecordSample(stored_sample(10)),
            RecordingWrite::StartRecording(stored_sample(20)),
            RecordingWrite::RecordSample(stored_sample(21)),
        ];
        assert_eq!(results(&stored(), writes), [(20, 21)]);
    }

    #[test]
    fn deleted_recording_gives_no_result() {
        let writes = vec![RecordingWrite::DiscardRecording];
        assert_eq!(results(&stored(), writes), []);
    }

    #[test]
    fn worker_stops_when_the_report_fails() {
        let (worker, _write) = ContestWorker::new(&stored());
        worker.run(|_| None, || true, |_| false);
    }

    #[test]
    fn stopped_driver_stops_the_calculation() {
        let (worker, write) = ContestWorker::new(&stored());
        drop(write);
        worker.run(
            |_| None,
            || false,
            |_| panic!("no result should be reported"),
        );
    }
}
