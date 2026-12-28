use realfft::num_complex::Complex;
use realfft::{RealFftPlanner, RealToComplex};
use std::f64::consts::TAU;
use std::sync::Arc;

/// The power that is added before a conversion to dB. Full scale is 1. Digital silence would have no
/// value in dB without it.
pub const SILENCE: f64 = 1e-12;

/// Calculates the power spectrum of a fixed number of samples.
pub struct Spectrum {
    fft: Arc<dyn RealToComplex<f64>>,
    /// The weights of a Hann window.
    window: Vec<f64>,
    input: Vec<f64>,
    output: Vec<Complex<f64>>,
    scratch: Vec<Complex<f64>>,
}

impl Spectrum {
    pub fn new(size: usize) -> Self {
        let fft = RealFftPlanner::new().plan_fft_forward(size);
        let angles = (0..size).map(|index| TAU * index as f64 / (size - 1) as f64);
        Self {
            window: angles.map(|angle| 0.5 - 0.5 * angle.cos()).collect(),
            input: fft.make_input_vec(),
            output: fft.make_output_vec(),
            scratch: fft.make_scratch_vec(),
            fft,
        }
    }

    /// Returns the power of each bin, without the bin at half of the sample rate.
    ///
    /// # Panics
    ///
    /// Panics if the number of samples is not the size of the spectrum.
    pub fn power(&mut self, samples: &[f64]) -> Vec<f64> {
        self.input.copy_from_slice(samples);
        for (sample, weight) in self.input.iter_mut().zip(&self.window) {
            *sample *= weight;
        }
        self.fft
            .process_with_scratch(&mut self.input, &mut self.output, &mut self.scratch)
            .expect("the buffers fit the size of the spectrum");

        let scale = (samples.len() as f64).powi(2);
        let bins = &self.output[..samples.len() / 2];
        bins.iter().map(|bin| bin.norm_sqr() / scale).collect()
    }
}

/// Returns the height of each of the first `count` bins in dB.
///
/// The height is the difference to the median of the bins around it, up to a distance of `reach`
/// bins. A line has a large height. Broad sound, such as wind, has a small height, also when it is
/// loud.
///
/// # Panics
///
/// Panics if `power` has fewer than `count + reach` bins.
pub fn line_heights(power: &[f64], reach: usize, count: usize) -> Vec<f64> {
    let power = power[..count + reach].iter();
    let levels: Vec<_> = power
        .map(|power| 10.0 * (power + SILENCE).log10())
        .collect();
    let mut around = Vec::with_capacity(2 * reach + 1);
    let height = |bin: usize| {
        around.clear();
        // The first bin stands in for the missing bins below it.
        around.extend((bin..=bin + 2 * reach).map(|index| levels[index.saturating_sub(reach)]));
        let (_, median, _) = around.select_nth_unstable_by(reach, f64::total_cmp);
        levels[bin] - *median
    };
    (0..count).map(height).collect()
}

/// Returns the maximum of each value and its two neighbors.
///
/// A line between two bins, or a line that moves, has its maximum beside the expected bin.
pub fn widened(values: &[f64]) -> Vec<f64> {
    let maximum = |index: usize| {
        let near = &values[index.saturating_sub(1)..values.len().min(index + 2)];
        near.iter().copied().fold(f64::NEG_INFINITY, f64::max)
    };
    (0..values.len()).map(maximum).collect()
}
