use updraft_polar::{GlidePolar, PolarCoefficients};
use updraft_units::Mass;

/// Returns the polar of a JS3 with 18 m and a reference mass of 500 kg, which is
/// also the glider of the recorded test flight.
///
/// The values are fixed. A correction of an aircraft preset must not change the
/// results of these tests.
pub fn polar() -> GlidePolar {
    let coefficients = PolarCoefficients::new(0.001_192_32, -0.059_76, 1.27)
        .expect("the coefficients describe a polar");
    GlidePolar::new(coefficients, Mass::from_kilograms(500.)).expect("the mass is positive")
}
