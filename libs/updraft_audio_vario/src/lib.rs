//! Synthesizes the tone of an audio vario.
//!
//! - Zero and sink sound as a continuous tone. Climb sounds as beeps, with pauses of the same
//!   length.
//! - The pitch is 200 Hz at -5 m/s, 500 Hz at zero, and 1500 Hz at +5 m/s. It changes linearly
//!   between these values, also during a beep.
//! - The beeps get faster with the climb, from 2 per second to 5.5 per second at +5 m/s.
//! - Stronger climb and sink sound like +5 m/s and -5 m/s.

use std::f64::consts::TAU;
use updraft_units::Speed;

/// The climb in m/s with the highest pitch. The lowest pitch is at the same sink.
const FULL_SCALE: f64 = 5.0;
/// The strongest climb in m/s that still sounds as a continuous tone.
const MAX_CONTINUOUS_CLIMB: f64 = 0.1;

/// The pitch in Hz at full sink.
const SINK_PITCH: f64 = 200.0;
/// The pitch in Hz without climb or sink.
const ZERO_PITCH: f64 = 500.0;
/// The pitch in Hz at full climb.
const CLIMB_PITCH: f64 = 1500.0;

/// The beeps per second in very weak climb.
const BEEP_RATE: f64 = 2.08;
/// The additional beeps per second at full climb.
const BEEP_RATE_INCREASE: f64 = 3.45;

/// The time in seconds in which a beep fades in or out. The tone would click without it.
const FADE_TIME: f64 = 0.025;
/// The time constant in seconds with which the tone glides to a new climb. The pitch would jump
/// without it, because a new climb usually arrives only once per second.
const GLIDE_TIME_CONSTANT: f64 = 0.2;

/// Generates the samples of the tone. The climb can change between any two samples.
#[derive(Clone, Debug)]
pub struct AudioVario {
    /// The time between two samples in seconds.
    sample_interval: f64,
    /// The latest climb in m/s, or `None` for silence.
    target: Option<f64>,
    /// The climb in m/s that the tone plays. It glides to `target`.
    climb: f64,
    /// Whether the tone sounds. It does not during the pause after a beep and without a climb.
    sounds: bool,
    /// The time in seconds since the start of the beep or the pause. It is zero during a
    /// continuous tone.
    elapsed: f64,
    /// The volume from 0 to 1, which follows `sounds` with a fade.
    gain: f64,
    /// The position in the sine wave from 0 to 1.
    phase: f64,
}

impl AudioVario {
    /// Creates a silent vario. `sample_rate` is the number of samples per second.
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_interval: 1.0 / f64::from(sample_rate),
            target: None,
            climb: 0.0,
            sounds: false,
            elapsed: 0.0,
            gain: 0.0,
            phase: 0.0,
        }
    }

    /// Changes the climb. `None` fades the tone out.
    ///
    /// The tone glides from one climb to the next. After silence, it starts directly at the new
    /// climb.
    pub fn set_climb(&mut self, climb: Option<Speed>) {
        let climb = climb.map(Speed::as_meters_per_second);
        if let (None, Some(climb)) = (self.target, climb) {
            self.climb = climb;
            self.sounds = true;
            self.elapsed = 0.0;
        }
        self.target = climb;
    }

    /// Returns the next sample of the tone, from -1 to 1.
    pub fn next_sample(&mut self) -> f32 {
        if let Some(target) = self.target {
            let weight = 1.0 - (-self.sample_interval / GLIDE_TIME_CONSTANT).exp();
            self.climb += weight * (target - self.climb);
            self.advance_beep();
        } else {
            self.sounds = false;
        }

        let fade = self.sample_interval / FADE_TIME;
        self.gain = match self.sounds {
            true => (self.gain + fade).min(1.0),
            false => (self.gain - fade).max(0.0),
        };
        if self.gain == 0.0 {
            return 0.0;
        }
        self.phase = (self.phase + self.pitch() * self.sample_interval).fract();
        (self.gain * (TAU * self.phase).sin()) as f32
    }

    /// Changes between a beep and its pause when the current one is over.
    ///
    /// The latest climb sets the length. A stronger climb therefore also shortens a beep that has
    /// already started.
    fn advance_beep(&mut self) {
        if self.climb <= MAX_CONTINUOUS_CLIMB {
            self.sounds = true;
            self.elapsed = 0.0;
            return;
        }
        let beeps_per_second = BEEP_RATE + BEEP_RATE_INCREASE * self.deflection();
        self.elapsed += self.sample_interval;
        if self.elapsed >= 0.5 / beeps_per_second {
            self.sounds = !self.sounds;
            self.elapsed = 0.0;
        }
    }

    /// The position of a vario needle for the climb, from -1 at full sink to 1 at full climb.
    fn deflection(&self) -> f64 {
        (self.climb / FULL_SCALE).clamp(-1.0, 1.0)
    }

    /// The pitch in Hz.
    fn pitch(&self) -> f64 {
        let deflection = self.deflection();
        let range = match deflection > 0.0 {
            true => CLIMB_PITCH - ZERO_PITCH,
            false => ZERO_PITCH - SINK_PITCH,
        };
        ZERO_PITCH + range * deflection
    }
}
