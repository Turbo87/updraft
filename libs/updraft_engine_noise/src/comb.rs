use crate::convolve::convolve;
use crate::spectrum::{SILENCE, Spectrum, line_heights, widened};

/// The number of samples for one spectrum. At 4 kHz, the bins of 2 Hz separate the lines of a slow
/// engine, and 0.5 s is short enough for a pitch that changes with the power.
pub const WINDOW: usize = 2048;

/// The bins on each side of a line that set its height, which are 20 Hz. A larger distance makes
/// lines out of the broad resonances of a cockpit. A smaller one hides real lines.
const HEIGHT_REACH: usize = 10;

/// The lowest pitch of an engine in Hz. The pitch is the distance of the lines. It is the rate of the
/// shaft, the blades, or the ignition, or half of it.
const MIN_ENGINE_PITCH: f64 = 25.0;
/// The highest pitch of an engine in Hz.
const MAX_ENGINE_PITCH: f64 = 200.0;
/// The lowest pitch in Hz of other tones, such as speech, music, or a vario.
const MIN_OTHER_PITCH: f64 = 85.0;
/// The highest pitch in Hz of other tones.
const MAX_OTHER_PITCH: f64 = 800.0;
/// The ratio of two pitches in a row. Each line covers 3 bins, so there are no gaps up to 800 Hz.
const PITCH_STEP: f64 = 1.008;
/// The number of harmonics for each pitch.
const HARMONICS: u32 = 10;
/// The lowest line in Hz. Phones remove the sound below it.
const MIN_LINE: f64 = 35.0;
/// The highest line in Hz. The steps between the pitches are too large above it.
const MAX_LINE: f64 = 800.0;

/// The height in dB at which a line and noise are equally likely. Noise is above 6.6 dB in 10 % of the
/// lines and above 9.6 dB in 1 %. Clear lines of an engine have 10 to 35 dB.
const LINE_CENTER: f64 = 6.3;
/// The height in dB that changes the odds of a line by a factor of `e`.
const LINE_SCALE: f64 = 2.0;
/// The share of the harmonics that have a line at low power.
const LINES_AT_LOW_POWER: f64 = 0.5;
/// The share of the harmonics that have a line at full power.
const LINES_AT_FULL_POWER: f64 = 0.9;
/// The weight of each harmonic. It is below 1, because the harmonics and the overlapping spectra are
/// not independent.
const EVIDENCE_WEIGHT: f64 = 0.3;
/// The lowest log odds for an engine from the lines of one spectrum.
const MIN_EVIDENCE: f64 = -1.0;
/// The highest log odds for an engine from the lines of one spectrum. A rare sound must therefore
/// last for several seconds before it counts as an engine.
const MAX_EVIDENCE: f64 = 1.5;

/// The loudness in dB below which sound counts against an engine. Full scale is 0. An engine with a
/// propeller has -5 to -16 dB in the cockpit, so a phone with 20 dB less gain still works.
const QUIET: f64 = -34.0;
/// The log odds against an engine for each dB below [`QUIET`].
const QUIET_WEIGHT: f64 = 0.1;

/// The engine starts per second. Real starts are rarer, but a missed engine is worse than a false one.
const ENGINE_START: f64 = 1.0 / 300.0;
/// The engine stops per second.
const ENGINE_STOP: f64 = 1.0 / 300.0;
/// The starts and the stops of other tones per second.
const OTHER_CHANGE: f64 = 1.0 / 3.0;
/// The changes per second between low and full power.
const POWER_CHANGE: f64 = 1.0 / 10.0;
/// The probability that the pitch of an engine moves to the next higher pitch until the next spectrum.
/// It is the same for the next lower pitch.
const PITCH_DRIFT: f64 = 0.2;
/// The probability that the pitch of an engine jumps to any other pitch until the next spectrum. This
/// happens when the pilot changes the power fast.
const PITCH_JUMP: f64 = 0.06;

/// One harmonic of a pitch.
struct Harmonic {
    /// The bin of the harmonic in the spectrum.
    bin: usize,
    /// The influence of the harmonic from 0 to 1.
    weight: f64,
}

/// The probabilities of the two power states of an engine.
#[derive(Default)]
pub struct EngineProbability {
    pub low_power: f64,
    pub full_power: f64,
}

/// Looks for the lines of an engine at the multiples of one pitch.
///
/// This is a hidden Markov model with four states: no tones, other tones, an engine at low power, and
/// an engine at full power. The pitch of an engine changes slowly, but the pitch of other tones can be
/// anywhere in the next spectrum. Steady lines are therefore an engine, and speech is not.
pub struct CombFilter {
    /// The time between two updates in seconds.
    interval: f64,
    spectrum: Spectrum,
    /// The harmonics of each pitch, from the lowest pitch to the highest one.
    pitches: Vec<Vec<Harmonic>>,
    /// The index of the lowest pitch for other tones.
    first_other_pitch: usize,
    /// The number of bins with a height.
    bin_count: usize,
    /// The probability of no tones.
    none: f64,
    /// The probability of other tones.
    other: f64,
    /// The probability of an engine at low power for each pitch up to [`MAX_ENGINE_PITCH`].
    low: Vec<f64>,
    /// The probability of an engine at full power for the same pitches.
    full: Vec<f64>,
}

impl CombFilter {
    /// `sample_rate` is the number of samples per second, and `interval` is the time between two
    /// updates in seconds.
    pub fn new(sample_rate: f64, interval: f64) -> Self {
        let harmonics = |pitch: f64| {
            let lines =
                (1..=HARMONICS).map(|number| (f64::from(number), f64::from(number) * pitch));
            let audible = lines.filter(|(_, line)| (MIN_LINE..=MAX_LINE).contains(line));
            let harmonics = audible.map(|(number, line)| Harmonic {
                bin: (line * WINDOW as f64 / sample_rate).round_ties_even() as usize,
                // Most energy of an engine is in the first harmonics.
                weight: (4.0 / number).min(1.0),
            });
            harmonics.collect::<Vec<_>>()
        };

        let last_pitch = ((MAX_OTHER_PITCH / MIN_ENGINE_PITCH).ln() / PITCH_STEP.ln()) as i32;
        let pitches = (0..=last_pitch).map(|step| MIN_ENGINE_PITCH * PITCH_STEP.powi(step));
        let pitches = pitches.collect::<Vec<_>>();
        let engine_pitches = pitches.partition_point(|pitch| *pitch <= MAX_ENGINE_PITCH);
        let first_other_pitch = pitches.partition_point(|pitch| *pitch < MIN_OTHER_PITCH);
        let pitches = pitches.into_iter().map(harmonics).collect::<Vec<_>>();
        let last_bin = pitches.iter().flatten().map(|harmonic| harmonic.bin).max();

        Self {
            interval,
            spectrum: Spectrum::new(WINDOW),
            pitches,
            first_other_pitch,
            // `widened()` also needs the bin above the highest line.
            bin_count: last_bin.unwrap_or_default() + 2,
            none: 1.0,
            other: 0.0,
            low: vec![0.0; engine_pitches],
            full: vec![0.0; engine_pitches],
        }
    }

    /// Returns the probability of an engine at the end of the samples.
    ///
    /// # Panics
    ///
    /// Panics if the number of samples is not [`WINDOW`].
    pub fn update(&mut self, samples: &[f64]) -> EngineProbability {
        let power = self.spectrum.power(samples);
        let heights = widened(&line_heights(&power, HEIGHT_REACH, self.bin_count));
        let line_odds = heights.iter().map(|height| {
            let log_odds = (height - LINE_CENTER) / LINE_SCALE;
            log_odds.clamp(-3.0, 2.0).exp()
        });
        let line_odds = line_odds.collect::<Vec<_>>();

        let unlimited_low_evidence = self.evidence(&line_odds, LINES_AT_LOW_POWER);
        let full_evidence = self.evidence(&line_odds, LINES_AT_FULL_POWER);
        let limited = |evidence: &f64| evidence.clamp(MIN_EVIDENCE, MAX_EVIDENCE);
        let low_evidence = unlimited_low_evidence
            .iter()
            .map(limited)
            .collect::<Vec<_>>();

        let mean_square = samples.iter().map(|sample| sample * sample).sum::<f64>() / WINDOW as f64;
        let loudness = 10.0 * (mean_square + SILENCE).log10();
        let quiet = (loudness - QUIET).min(0.0) * QUIET_WEIGHT;

        let engine = self.low.iter().sum::<f64>() + self.full.iter().sum::<f64>();
        let not_engine = self.none + self.other;
        let start = not_engine * self.interval * ENGINE_START / self.low.len() as f64;
        let stop = self.interval * ENGINE_STOP;
        let power_change = self.interval * POWER_CHANGE;
        let same_power = 1.0 - stop - power_change;
        let other_change = self.interval * OTHER_CHANGE;
        let same_tones = 1.0 - self.interval * ENGINE_START - other_change;

        let none = self.none * same_tones + self.other * other_change + engine * stop;
        let other = self.other * same_tones + self.none * other_change;
        // The pitch of other tones is equally likely everywhere, so the mean of the odds is enough.
        let other_evidence = &low_evidence[self.first_other_pitch..];
        let other_odds = other_evidence
            .iter()
            .map(|evidence| evidence.exp())
            .sum::<f64>();
        let other = other * other_odds / other_evidence.len() as f64;

        let low_before = drifted(&self.low);
        let full_before = drifted(&self.full);
        for (pitch, low_evidence) in low_evidence[..self.low.len()].iter().enumerate() {
            let (low, full) = (low_before[pitch], full_before[pitch]);
            let more_power = full_evidence[pitch] - unlimited_low_evidence[pitch];
            let low_odds = (low_evidence + quiet).exp();
            let full_odds = (low_evidence + more_power.clamp(-1.0, 1.0) + quiet).exp();
            self.low[pitch] = (low * same_power + full * power_change + start) * low_odds;
            self.full[pitch] = (full * same_power + low * power_change) * full_odds;
        }

        let low_power = self.low.iter().sum::<f64>();
        let full_power = self.full.iter().sum::<f64>();
        let total = none + other + low_power + full_power;
        self.none = none / total;
        self.other = other / total;
        let engine = self.low.iter_mut().chain(&mut self.full);
        engine.for_each(|probability| *probability /= total);
        EngineProbability {
            low_power: low_power / total,
            full_power: full_power / total,
        }
    }

    /// Returns the log odds of each pitch, if this share of its harmonics has a line.
    fn evidence(&self, line_odds: &[f64], share: f64) -> Vec<f64> {
        let odds = line_odds
            .iter()
            .map(|odds| (1.0 - share + share * odds).ln());
        let odds = odds.collect::<Vec<_>>();
        let weighted = |harmonic: &Harmonic| harmonic.weight * odds[harmonic.bin];
        let sum = |harmonics: &[Harmonic]| harmonics.iter().map(weighted).sum::<f64>();
        let evidence = |harmonics: &Vec<Harmonic>| EVIDENCE_WEIGHT * sum(harmonics);
        self.pitches.iter().map(evidence).collect()
    }
}

/// Moves the pitch of an engine by the time between two updates.
fn drifted(state: &[f64]) -> Vec<f64> {
    let mut moved = convolve(state, &[PITCH_DRIFT, 1.0 - 2.0 * PITCH_DRIFT, PITCH_DRIFT]);
    let jump = PITCH_JUMP * state.iter().sum::<f64>() / state.len() as f64;
    for probability in &mut moved {
        *probability = (1.0 - PITCH_JUMP) * *probability + jump;
    }
    moved
}
