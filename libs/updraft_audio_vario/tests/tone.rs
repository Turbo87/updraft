use approx::assert_abs_diff_eq;
use claims::{assert_ge, assert_le};
use std::f64::consts::TAU;
use std::fmt::Write as _;
use updraft_audio_vario::AudioVario;
use updraft_units::Speed;

const SAMPLE_RATE: u32 = 48_000;
const SAMPLES_PER_MILLISECOND: usize = 48;

fn climb(meters_per_second: f64) -> Option<Speed> {
    Some(Speed::from_meters_per_second(meters_per_second))
}

fn vario(meters_per_second: f64) -> AudioVario {
    let mut vario = AudioVario::new(SAMPLE_RATE);
    vario.set_climb(climb(meters_per_second));
    vario
}

fn render(vario: &mut AudioVario, milliseconds: usize) -> Vec<f32> {
    let samples = 0..milliseconds * SAMPLES_PER_MILLISECOND;
    samples.map(|_| vario.next_sample()).collect()
}

fn is_silent(samples: &[f32]) -> bool {
    samples.iter().all(|sample| *sample == 0.0)
}

/// Returns the parts of a recording between its pauses. Silence of more than 1 ms is a pause. A
/// single sample of a tone can also be zero.
fn beeps(samples: &[f32]) -> Vec<&[f32]> {
    let mut beeps = Vec::new();
    let mut start = None;
    let mut end = 0;
    for (index, sample) in samples.iter().enumerate() {
        if *sample != 0.0 {
            start.get_or_insert(index);
            end = index;
        } else if index - end > SAMPLES_PER_MILLISECOND
            && let Some(start) = start.take()
        {
            beeps.push(&samples[start..=end]);
        }
    }
    beeps.extend(start.map(|start| &samples[start..=end]));
    beeps
}

/// Returns the mean frequency in Hz between the first and the last upward zero crossing.
fn frequency(samples: &[f32], sample_rate: u32) -> f64 {
    let pairs = samples.windows(2).enumerate();
    let crossings = pairs
        .filter(|(_, pair)| pair[0] < 0.0 && pair[1] >= 0.0)
        .map(|(index, pair)| index as f64 + f64::from(pair[0] / (pair[0] - pair[1])))
        .collect::<Vec<_>>();
    let periods = crossings.len() - 1;
    periods as f64 * f64::from(sample_rate) / (crossings[periods] - crossings[0])
}

/// Returns the largest difference between two consecutive samples. A click has a large one.
fn largest_step(samples: &[f32]) -> f64 {
    let steps = samples.windows(2).map(|pair| (pair[1] - pair[0]).abs());
    steps.fold(0.0, f32::max).into()
}

/// Returns the largest step of a sine wave at full volume, plus the step of a fade of 25 ms.
fn step_limit(pitch: f64) -> f64 {
    TAU * pitch / f64::from(SAMPLE_RATE) + 1.0 / (25 * SAMPLES_PER_MILLISECOND) as f64
}

#[test]
fn pitch_and_beeps_follow_the_climb() {
    let mut table = String::from("climb in m/s  pitch in Hz  beeps in 10 s  first beep in ms\n");
    for value in [-8.0, -5.0, -2.5, 0.0, 0.1, 0.11, 1.0, 2.5, 5.0, 8.0] {
        let samples = render(&mut vario(value), 10_000);
        let beeps = beeps(&samples);
        let pitch = frequency(beeps[0], SAMPLE_RATE);
        let length = beeps[0].len() / SAMPLES_PER_MILLISECOND;
        let count = beeps.len();
        writeln!(
            table,
            "{value:>12.2} {pitch:>12.0} {count:>14} {length:>17}"
        )
        .unwrap();
    }
    insta::assert_snapshot!(table);
}

#[test]
fn sample_rate_does_not_change_the_pitch() {
    let mut vario = AudioVario::new(44_100);
    vario.set_climb(climb(0.0));

    let samples = (0..44_100).map(|_| vario.next_sample()).collect::<Vec<_>>();

    assert_abs_diff_eq!(frequency(&samples, 44_100), 500.0, epsilon = 0.1);
}

#[test]
fn new_climb_glides_without_a_click() {
    let mut vario = vario(-5.0);
    let mut samples = render(&mut vario, 1_000);
    vario.set_climb(climb(5.0));
    samples.extend(render(&mut vario, 1_000));
    vario.set_climb(climb(-5.0));
    samples.extend(render(&mut vario, 3_000));

    assert_le!(largest_step(&samples), step_limit(1500.0));
    let end = &samples[4_500 * SAMPLES_PER_MILLISECOND..];
    assert_abs_diff_eq!(frequency(end, SAMPLE_RATE), 200.0, epsilon = 0.1);
}

#[test]
fn stronger_climb_shortens_the_current_beep() {
    let steady = render(&mut vario(0.2), 1_000);
    let mut vario = vario(0.2);
    let mut rising = render(&mut vario, 50);
    vario.set_climb(climb(5.0));
    rising.extend(render(&mut vario, 1_000));

    let first_beep = |samples| beeps(samples)[0].len() / SAMPLES_PER_MILLISECOND;
    assert_eq!(first_beep(&steady), 250);
    assert_eq!(first_beep(&rising), 169);
}

#[test]
fn missing_climb_fades_out_and_the_next_climb_starts_directly() {
    let mut vario = AudioVario::new(SAMPLE_RATE);
    assert!(is_silent(&render(&mut vario, 100)));

    vario.set_climb(climb(-1.0));
    render(&mut vario, 1_000);
    vario.set_climb(None);
    let fade = render(&mut vario, 25);
    assert_ge!(beeps(&fade)[0].len(), 24 * SAMPLES_PER_MILLISECOND);
    assert_le!(largest_step(&fade), step_limit(440.0));
    assert!(is_silent(&render(&mut vario, 1_000)));

    vario.set_climb(climb(2.5));
    let samples = render(&mut vario, 100);
    assert_ne!(samples[0], 0.0);
    assert_abs_diff_eq!(frequency(&samples, SAMPLE_RATE), 1000.0, epsilon = 0.1);
}
