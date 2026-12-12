use updraft_units::Length;

/// Air density relative to sea level in the International Standard Atmosphere (ISA).
///
/// The temperature decreases with altitude up to 11,000 m. Above this altitude,
/// the function uses the constant temperature of the layer up to 20,000 m. The
/// ISA temperature increases again above 20,000 m, so the result there is too
/// high, by about 1.4 % at 25,000 m.
pub fn isa_density_ratio(altitude: Length) -> f64 {
    const LAPSE_RATE: f64 = 2.255_77e-5;
    const EXPONENT: f64 = 4.255_88;
    const TROPOPAUSE: f64 = 11_000.;
    /// `R * T / g` in meters, for the constant temperature of 216.65 K.
    const SCALE_HEIGHT: f64 = 6_341.62;

    let altitude = altitude.as_meters();
    let temperature_ratio = 1. - LAPSE_RATE * altitude.min(TROPOPAUSE);
    let density_ratio = temperature_ratio.powf(EXPONENT);
    if altitude <= TROPOPAUSE {
        density_ratio
    } else {
        density_ratio * ((TROPOPAUSE - altitude) / SCALE_HEIGHT).exp()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;

    #[test]
    fn the_isa_model_matches_the_published_density_ratios() {
        let at_1000m = isa_density_ratio(Length::from_meters(1000.));
        let at_3000m = isa_density_ratio(Length::from_meters(3000.));
        let at_5000m = isa_density_ratio(Length::from_meters(5000.));

        assert_abs_diff_eq!(isa_density_ratio(Length::ZERO), 1., epsilon = 1e-9);
        assert_abs_diff_eq!(at_1000m, 0.9075, epsilon = 0.0005);
        assert_abs_diff_eq!(at_3000m, 0.7423, epsilon = 0.0005);
        assert_abs_diff_eq!(at_5000m, 0.6012, epsilon = 0.0005);
    }

    /// The published values come from Table I (geopotential altitude) of the
    /// U.S. Standard Atmosphere, 1976, which is identical to the ISA up to 32 km.
    #[test]
    fn density_ratios_around_the_tropopause() {
        let ratio = |altitude| isa_density_ratio(Length::from_meters(altitude));

        assert_abs_diff_eq!(ratio(8_000.), 0.42871, epsilon = 1e-5);
        assert_abs_diff_eq!(ratio(10_900.), 0.30089, epsilon = 1e-5);
        assert_abs_diff_eq!(ratio(11_000.), 0.29708, epsilon = 1e-5);

        assert_abs_diff_eq!(ratio(11_100.), 0.29243, epsilon = 1e-5);
        assert_abs_diff_eq!(ratio(12_000.), 0.25374, epsilon = 1e-5);
        assert_abs_diff_eq!(ratio(15_000.), 0.15810, epsilon = 1e-5);
        assert_abs_diff_eq!(ratio(20_000.), 0.071865, epsilon = 1e-5);
    }
}
