//! Calculates the engine noise level (ENL) from the sound that a microphone records in the cockpit.
//!
//! An engine and its propeller make lines in the spectrum at the multiples of one pitch. A jet
//! turbine makes one high line that moves when the turbine changes its speed. [`EngineNoiseMeter`]
//! looks for these lines. The loudness has no influence, except that very quiet sound counts against
//! an engine with a propeller. Loud wind, speech, and vario tones therefore usually get a low level.
//!
//! - A clear engine needs about 2 seconds to reach a level of 500.
//! - An engine at full power has a level of up to 990. An engine at low power and a jet turbine have
//!   about 620.
//! - The level shows how clear the lines are and not how much power the engine has. An idle engine can
//!   also reach 990.
//!
//! Some sounds get a wrong level:
//!
//! - Loud wind can hide an engine at low power.
//! - A jet turbine gets a low level when its whistle is weak or never changes its pitch.
//! - The engine of another aircraft, such as a tow plane, gets the same level as an engine of the
//!   glider.
//! - A canopy or a vent that whistles with a changing pitch can get the level of a jet turbine.

mod comb;
mod convolve;
mod low_pass;
mod spectrum;
mod whine;

use comb::CombFilter;
use low_pass::LowPass;
use whine::WhineFilter;

/// The number of samples for one level. This is 0.25 s at 48 kHz.
const SAMPLES_PER_LEVEL: usize = 12_000;
/// The comb filter uses each 12th sample, because the lines of an engine are below 800 Hz.
const DECIMATION: usize = 12;

/// The level of an engine at low power.
const LEVEL_LOW_POWER: f64 = 620.0;
/// The level of an engine at full power.
const LEVEL_FULL_POWER: f64 = 990.0;
/// The level of a jet turbine.
const LEVEL_WHINE: f64 = 620.0;

/// The error for a sample rate other than 44100 Hz and 48000 Hz. It contains the rate in Hz.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("a sample rate of {0} Hz is not supported")]
pub struct UnsupportedSampleRate(pub u32);

/// Calculates the engine noise level of continuous sound.
///
/// Each level depends only on the sound before it. The memory use is constant.
pub struct EngineNoiseMeter {
    low_pass: LowPass,
    comb: CombFilter,
    whine: WhineFilter,
    /// The samples since the last level, from -1 to 1.
    block: Vec<f64>,
    /// The latest samples behind the low-pass filter, at the sample rate of the comb filter.
    low_band: Vec<f64>,
}

impl EngineNoiseMeter {
    /// Creates a meter for sound with one channel. `sample_rate` is the number of samples per second.
    ///
    /// # Errors
    ///
    /// Returns [`UnsupportedSampleRate`] if the sample rate is not 44100 Hz or 48000 Hz.
    pub fn new(sample_rate: u32) -> Result<Self, UnsupportedSampleRate> {
        if !matches!(sample_rate, 44_100 | 48_000) {
            return Err(UnsupportedSampleRate(sample_rate));
        }
        let sample_rate = f64::from(sample_rate);
        let level_interval = SAMPLES_PER_LEVEL as f64 / sample_rate;
        Ok(Self {
            low_pass: LowPass::default(),
            comb: CombFilter::new(sample_rate / DECIMATION as f64, level_interval),
            whine: WhineFilter::new(sample_rate, level_interval),
            block: Vec::with_capacity(SAMPLES_PER_LEVEL),
            low_band: Vec::new(),
        })
    }

    /// Takes the next samples and returns the levels from 0 to 999 that they complete.
    ///
    /// Each 12000 samples complete one level, which is 0.25 s at 48 kHz. The number of samples in one
    /// call does not change the levels. The first two levels can only show a jet turbine, because the
    /// search for the lines of an engine needs more sound.
    pub fn push(&mut self, samples: &[i16]) -> Vec<u16> {
        let mut levels = Vec::new();
        for sample in samples {
            self.block.push(f64::from(*sample) / 32_768.0);
            if self.block.len() == SAMPLES_PER_LEVEL {
                levels.push(self.level());
                self.block.clear();
            }
        }
        levels
    }

    /// Returns the level at the end of the current block.
    fn level(&mut self) -> u16 {
        let low_band = self
            .block
            .iter()
            .map(|sample| self.low_pass.filter(*sample));
        self.low_band.extend(low_band.step_by(DECIMATION));
        let excess = self.low_band.len().saturating_sub(comb::WINDOW);
        self.low_band.drain(..excess);

        let whine = self.whine.update(&self.block);
        let engine = match self.low_band.len() {
            comb::WINDOW => self.comb.update(&self.low_band),
            _ => Default::default(),
        };
        let level = LEVEL_LOW_POWER * engine.low_power + LEVEL_FULL_POWER * engine.full_power;
        level.max(LEVEL_WHINE * whine).round() as u16
    }
}
