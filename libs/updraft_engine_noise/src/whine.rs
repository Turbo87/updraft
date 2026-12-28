use crate::convolve::convolve;
use crate::spectrum::{Spectrum, line_heights, widened};
use std::ops::RangeInclusive;

/// The number of samples for one spectrum. At 48 kHz, it has bins of 12 Hz.
const WINDOW: usize = 4096;

/// The bins on each side of a line that set its height.
const HEIGHT_REACH: usize = 15;

/// The lowest line of a turbine in Hz. The pitch of a vario is below it.
const MIN_LINE: f64 = 3_000.0;
/// The highest line in Hz. Phones record only little sound above it.
const MAX_LINE: f64 = 12_000.0;

/// The height in dB at which a line and noise are equally likely. It is higher than for the comb
/// filter, because the highest of 768 bins of noise is above 9.1 dB in 5 % of the spectra. The line of
/// a turbine has 20 to 40 dB.
const LINE_CENTER: f64 = 10.0;
/// The height in dB that changes the odds of a line by a factor of `e`.
const LINE_SCALE: f64 = 2.0;
/// The lowest log odds for a line from one update. The harmonic of a tone always has this value.
const MIN_EVIDENCE: f64 = -1.0;
/// The highest log odds for a line from one update.
const MAX_EVIDENCE: f64 = 2.0;

/// The shares of a fast line that move by -3 to 3 bins until the next update. This is up to 140 Hz per
/// second for a turbine that changes its speed.
const FAST_DRIFT: [f64; 7] = [1.0 / 7.0; 7];
/// The shares of a nearly constant line that move by -1 to 1 bins until the next update.
const SLOW_DRIFT: [f64; 3] = [0.1, 0.8, 0.1];

/// The starts per second of a constant line, and also of a moving line.
const LINE_START: f64 = 1.0 / 1_000.0;
/// The stops of a line per second.
const LINE_STOP: f64 = 1.0 / 100.0;
/// The changes per second from a moving to a settled line. A turbine reaches a constant speed much more
/// often than it starts.
const SETTLE: f64 = 1.0 / 10.0;
/// The changes per second from a settled to a moving line.
const UNSETTLE: f64 = 1.0 / 10.0;

/// The range in Hz for a strong tone that has harmonics in the range of a turbine.
const TONE_RANGE: RangeInclusive<f64> = 400.0..=3_000.0;
/// The numbers of the harmonics that such a tone can have in the range of a turbine.
const TONE_HARMONICS: RangeInclusive<usize> = 2..=13;
/// The height in dB of a strong tone.
const TONE_HEIGHT: f64 = 12.0;

/// The smallest distance in Hz between the harmonics of a low tone.
///
/// The harmonics of a low tone are equally strong. A line is therefore a harmonic of such a tone if it
/// has strong neighbors at the same distance on both sides. A turbine has only much weaker lines beside
/// its line.
const MIN_NEIGHBOR_DISTANCE: f64 = 150.0;
/// The largest distance in Hz between the harmonics of a low tone.
const MAX_NEIGHBOR_DISTANCE: f64 = 1_200.0;
/// The lowest height in dB of a strong neighbor.
const NEIGHBOR_HEIGHT: f64 = 10.0;
/// The largest difference in dB between a line and a strong neighbor.
const NEIGHBOR_DROP: f64 = 10.0;

/// Looks for the single high line of a jet turbine.
///
/// This is a hidden Markov model with four states: no line, a constant line, a moving line, and a
/// settled line. A settled line is nearly constant now, but it moved fast before, like the line of a
/// turbine after its start. A line that never moved fast comes from electronics.
pub struct WhineFilter {
    /// The time between two updates in seconds.
    interval: f64,
    spectrum: Spectrum,
    /// The first bin in the range of a turbine.
    first_bin: usize,
    /// The bins of the tones that would have a harmonic at each bin in the range of a turbine.
    tone_bins: Vec<Vec<usize>>,
    /// The distances in bins between the harmonics of a low tone.
    neighbor_distances: RangeInclusive<usize>,
    /// The probability of no line.
    none: f64,
    /// The probability of a constant line for each bin in the range of a turbine.
    constant: Vec<f64>,
    /// The probability of a moving line for the same bins.
    moving: Vec<f64>,
    /// The probability of a settled line for the same bins.
    settled: Vec<f64>,
}

impl WhineFilter {
    /// `sample_rate` is the number of samples per second, and `interval` is the time between two
    /// updates in seconds.
    pub fn new(sample_rate: f64, interval: f64) -> Self {
        let bin_width = sample_rate / WINDOW as f64;
        let bin = |frequency: f64| (frequency / bin_width) as usize;
        let tone_bins = |line: usize| {
            let tones = TONE_HARMONICS.map(|number| line as f64 / number as f64);
            let tones = tones.map(f64::round_ties_even);
            let strong_tones = tones.filter(|tone| TONE_RANGE.contains(&(tone * bin_width)));
            strong_tones.map(|tone| tone as usize).collect()
        };

        let first_bin = bin(MIN_LINE);
        let tone_bins = (first_bin..bin(MAX_LINE))
            .map(tone_bins)
            .collect::<Vec<_>>();
        let lines = vec![0.0; tone_bins.len()];
        Self {
            interval,
            spectrum: Spectrum::new(WINDOW),
            first_bin,
            tone_bins,
            neighbor_distances: bin(MIN_NEIGHBOR_DISTANCE)..=bin(MAX_NEIGHBOR_DISTANCE),
            none: 1.0,
            constant: lines.clone(),
            moving: lines.clone(),
            settled: lines,
        }
    }

    /// Returns the probability of a jet turbine at the end of the samples.
    pub fn update(&mut self, samples: &[f64]) -> f64 {
        let odds = self.line_odds(samples);

        let start = self.none * self.interval * LINE_START / odds.len() as f64;
        let stop = self.interval * LINE_STOP;
        let settle = self.interval * SETTLE;
        let unsettle = self.interval * UNSETTLE;

        let states = [&self.constant, &self.moving, &self.settled];
        let any_line = states.into_iter().flatten().sum::<f64>();
        self.none = self.none * (1.0 - 2.0 * self.interval * LINE_START) + any_line * stop;

        let constant = convolve(&self.constant, &SLOW_DRIFT);
        let moving = convolve(&self.moving, &FAST_DRIFT);
        let settled = convolve(&self.settled, &SLOW_DRIFT);
        for (bin, odds) in odds.iter().enumerate() {
            let settling = self.moving[bin] * settle;
            let unsettling = self.settled[bin] * unsettle;
            self.constant[bin] = (constant[bin] * (1.0 - stop) + start) * odds;
            self.moving[bin] = (moving[bin] * (1.0 - stop - settle) + unsettling + start) * odds;
            self.settled[bin] = (settled[bin] * (1.0 - stop - unsettle) + settling) * odds;
        }

        let states = [&mut self.constant, &mut self.moving, &mut self.settled];
        let total = self.none + states.iter().flat_map(|state| state.iter()).sum::<f64>();
        self.none /= total;
        let lines = states.into_iter().flatten();
        lines.for_each(|probability| *probability /= total);
        self.moving.iter().chain(&self.settled).sum()
    }

    /// Returns the odds of a line for each bin in the range of a turbine.
    fn line_odds(&mut self, samples: &[f64]) -> Vec<f64> {
        // The last bin that `is_harmonic()` reads, plus one for `widened()`.
        let bin_count = self.first_bin + self.tone_bins.len() + self.neighbor_distances.end() + 1;

        let (windows, _) = samples.as_chunks::<WINDOW>();
        let count = windows.len() as f64;
        let mut power = vec![0.0; WINDOW / 2];
        for window in windows {
            for (sum, bin) in power.iter_mut().zip(self.spectrum.power(window)) {
                *sum += bin / count;
            }
        }

        let heights = line_heights(&power, HEIGHT_REACH, bin_count);
        let near = widened(&heights);
        let odds = self.tone_bins.iter().enumerate().map(|(index, tone_bins)| {
            let bin = self.first_bin + index;
            if self.is_harmonic(bin, tone_bins, heights[bin], &near) {
                return MIN_EVIDENCE.exp();
            }
            let log_odds = (heights[bin] - LINE_CENTER) / LINE_SCALE;
            log_odds.clamp(MIN_EVIDENCE, MAX_EVIDENCE).exp()
        });
        odds.collect()
    }

    /// Returns whether a line belongs to a tone with a lower pitch, such as the tone of a vario.
    fn is_harmonic(&self, bin: usize, tone_bins: &[usize], height: f64, near: &[f64]) -> bool {
        if tone_bins.iter().any(|tone| near[*tone] > TONE_HEIGHT) {
            return true;
        }
        let min_neighbor = NEIGHBOR_HEIGHT.max(height - NEIGHBOR_DROP);
        let is_strong = |bin: usize| near[bin] > min_neighbor;
        let mut distances = self.neighbor_distances.clone();
        distances.any(|distance| is_strong(bin - distance) && is_strong(bin + distance))
    }
}
