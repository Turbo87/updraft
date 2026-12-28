use claims::{assert_err_eq, assert_ok, assert_some_eq};
use std::f64::consts::TAU;
use std::fmt::Write as _;
use updraft_audio_vario::AudioVario;
use updraft_engine_noise::{EngineNoiseMeter, UnsupportedSampleRate};
use updraft_units::Speed;

const SAMPLE_RATE: u32 = 48_000;
const LEVELS_PER_SECOND: usize = 4;

/// The length of each sound in seconds.
const DURATION: u32 = 12;

/// A sound with samples from -1 to 1.
struct Sound {
    sample_rate: u32,
    samples: Vec<f64>,
}

impl Sound {
    fn silence(sample_rate: u32) -> Self {
        let samples = vec![0.0; (DURATION * sample_rate) as usize];
        Self {
            sample_rate,
            samples,
        }
    }

    /// Weak white noise, as every microphone has it.
    fn noise() -> Self {
        Self::silence(SAMPLE_RATE).with_noise(0.01)
    }

    /// Adds white noise with this amplitude.
    fn with_noise(mut self, amplitude: f64) -> Self {
        let mut state = 1_u32;
        for sample in &mut self.samples {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            *sample += amplitude * (f64::from(state) / f64::from(u32::MAX) * 2.0 - 1.0);
        }
        self
    }

    /// Adds a tone with this amplitude. `frequency` returns its frequency in Hz for a time in seconds.
    fn with_tone(mut self, amplitude: f64, frequency: impl Fn(f64) -> f64) -> Self {
        let interval = 1.0 / f64::from(self.sample_rate);
        let mut phase = 0.0_f64;
        for (index, sample) in self.samples.iter_mut().enumerate() {
            phase = (phase + frequency(index as f64 * interval) * interval).fract();
            *sample += amplitude * (TAU * phase).sin();
        }
        self
    }

    /// Adds these harmonics of an engine. `pitch` returns the pitch in Hz for a time in seconds.
    fn with_engine(
        self,
        harmonics: impl IntoIterator<Item = u32>,
        pitch: impl Fn(f64) -> f64,
    ) -> Self {
        harmonics.into_iter().fold(self, |sound, harmonic| {
            sound.with_tone(0.05, |time| f64::from(harmonic) * pitch(time))
        })
    }

    /// Adds the tone of the audio vario for this climb in m/s.
    fn with_vario(mut self, climb: f64) -> Self {
        let mut vario = AudioVario::new(self.sample_rate);
        vario.set_climb(Some(Speed::from_meters_per_second(climb)));
        for sample in &mut self.samples {
            *sample += 0.3 * f64::from(vario.next_sample());
        }
        self
    }

    fn quieter(mut self, factor: f64) -> Self {
        self.samples.iter_mut().for_each(|sample| *sample /= factor);
        self
    }

    fn pcm(&self) -> Vec<i16> {
        let samples = self.samples.iter();
        samples.map(|sample| (sample * 32_767.0) as i16).collect()
    }

    fn levels(&self) -> Vec<u16> {
        let mut meter = assert_ok!(EngineNoiseMeter::new(self.sample_rate));
        meter.push(&self.pcm())
    }
}

#[test]
fn levels_follow_the_sound() {
    let noise = Sound::noise;
    let every_harmonic = 1..=10;
    let some_harmonics = [1, 4, 6, 8];
    let steady = |_| 40.0;
    // The power changes after 6 seconds.
    let power_change = |time| if time < 6.0 { 40.0 } else { 70.0 };
    // The turbine reaches a constant speed after 6 seconds.
    let turbine = |time: f64| 5_000.0 + 100.0 * time.min(6.0);

    let engine = || noise().with_engine(every_harmonic.clone(), steady);
    let low_power = noise().with_engine(some_harmonics, steady);
    let changing_engine = noise().with_engine(every_harmonic.clone(), power_change);
    let sounds = [
        ("silence", Sound::silence(SAMPLE_RATE)),
        ("noise", noise()),
        ("engine, full power", engine()),
        ("engine, low power", low_power),
        ("engine, power change", changing_engine),
        ("engine, very quiet", engine().quieter(100.0)),
        ("vario, zero", noise().with_vario(0.0)),
        ("vario, climb", noise().with_vario(3.0)),
        ("turbine", noise().with_tone(0.05, turbine)),
        ("electronics", noise().with_tone(0.05, |_| 5_000.0)),
    ];

    let mut table = String::from("one level per second\n");
    for (name, sound) in sounds {
        write!(table, "{name:<20}").unwrap();
        for second in sound.levels().chunks(LEVELS_PER_SECOND) {
            write!(table, " {:>3}", second[LEVELS_PER_SECOND - 1]).unwrap();
        }
        table.push('\n');
    }
    insta::assert_snapshot!(table);
}

#[test]
fn block_size_does_not_change_the_levels() {
    let sound = Sound::noise().with_engine(1..=10, |time| 40.0 + time);
    let mut meter = assert_ok!(EngineNoiseMeter::new(SAMPLE_RATE));

    let samples = sound.pcm();
    let levels = samples.chunks(1_021).flat_map(|block| meter.push(block));

    assert_eq!(levels.collect::<Vec<_>>(), sound.levels());
}

#[test]
fn engine_has_a_high_level_at_the_lower_sample_rate() {
    let sound = Sound::silence(44_100).with_noise(0.01);
    let levels = sound.with_engine(1..=10, |_| 40.0).levels();

    // 12 seconds at 44.1 kHz have 44.1 blocks of 12000 samples.
    assert_eq!(levels.len(), 44);
    assert_some_eq!(levels.last(), &983);
}

#[test]
fn other_sample_rates_are_not_supported() {
    let meter = EngineNoiseMeter::new(16_000).map(|_| ());
    assert_err_eq!(meter, UnsupportedSampleRate(16_000));
}
