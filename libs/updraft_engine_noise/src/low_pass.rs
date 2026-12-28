/// The coefficients of one second-order section: `b0`, `b1`, `b2`, `a1`, and `a2`.
type Section = [f64; 5];

/// A Chebyshev filter of type 2 and order 8. It lowers all sound above 1/24 of the sample rate by at
/// least 60 dB. This is half of the sample rate after the decimation.
#[expect(clippy::excessive_precision)]
const SECTIONS: [Section; 4] = [
    [
        9.7635533987320763e-04,
        -7.3070213362624609e-04,
        9.7635533987320785e-04,
        -1.5884752753963116e+00,
        6.3324422282807002e-01,
    ],
    [
        1.0,
        -1.7873266686647009e+00,
        1.0,
        -1.6898468241173277e+00,
        7.2888433273814723e-01,
    ],
    [
        1.0,
        -1.9021700936359587e+00,
        9.9999999999999956e-01,
        -1.8118823499172230e+00,
        8.4523356554428641e-01,
    ],
    [
        1.0,
        -1.9292030098675637e+00,
        1.0000000000000002e+00,
        -1.9187953520300085e+00,
        9.4967718461541284e-01,
    ],
];

/// Removes the sound that the comb filter would otherwise hear at a wrong frequency after the
/// decimation.
#[derive(Default)]
pub struct LowPass {
    /// The two delayed values of each section.
    delays: [[f64; 2]; SECTIONS.len()],
}

impl LowPass {
    /// Returns the filtered value of the next sample.
    pub fn filter(&mut self, sample: f64) -> f64 {
        let sections = SECTIONS.iter().zip(&mut self.delays);
        sections.fold(sample, |input, ([b0, b1, b2, a1, a2], delays)| {
            let output = b0 * input + delays[0];
            delays[0] = b1 * input - a1 * output + delays[1];
            delays[1] = b2 * input - a2 * output;
            output
        })
    }
}
