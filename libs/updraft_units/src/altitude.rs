//! Reference-qualified altitude types.
//!
//! Absolute altitude values need a vertical reference. [`MslAltitude`] uses
//! mean sea level, [`EllipsoidAltitude`] uses the WGS84 ellipsoid, and
//! [`PressureAltitude`] uses the standard 1013.25 hPa pressure datum.

use crate::{Length, Pressure};

/// An altitude above mean sea level (i.e. the geoid).
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(any(test, feature = "approx"), derive(approx::RelativeEq))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MslAltitude(Length);

impl MslAltitude {
    pub const ZERO: Self = Self(Length::ZERO);

    pub const fn new(length: Length) -> Self {
        Self(length)
    }

    pub const fn into_inner(self) -> Length {
        self.0
    }
}

/// An altitude above the WGS84 ellipsoid.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(any(test, feature = "approx"), derive(approx::RelativeEq))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EllipsoidAltitude(Length);

impl EllipsoidAltitude {
    pub const fn new(length: Length) -> Self {
        Self(length)
    }

    pub const fn into_inner(self) -> Length {
        self.0
    }
}

/// An ISA altitude referenced to the standard 1013.25 hPa pressure datum.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[cfg_attr(any(test, feature = "approx"), derive(approx::RelativeEq))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PressureAltitude(Length);

impl PressureAltitude {
    pub const fn new(length: Length) -> Self {
        Self(length)
    }

    /// Returns the altitude with this static pressure in the ICAO standard atmosphere.
    ///
    /// The temperature decreases with altitude up to 11,000 m. The formula uses this decrease also
    /// above this altitude, so the result there is too low, by about 230 m at 15,000 m.
    pub fn from_pressure(pressure: Pressure) -> Self {
        const SEA_LEVEL_PRESSURE: Pressure = Pressure::from_hectopascals(1013.25);
        /// The altitude in meters where the temperature would be 0 K. It is 288.15 K at sea level and
        /// decreases by 0.0065 K/m.
        const ZERO_TEMPERATURE_ALTITUDE: f64 = 44_330.769;
        const EXPONENT: f64 = 0.190_263;

        let ratio = pressure.as_pascals() / SEA_LEVEL_PRESSURE.as_pascals();
        let meters = ZERO_TEMPERATURE_ALTITUDE * (1. - ratio.powf(EXPONENT));
        Self(Length::from_meters(meters))
    }

    pub const fn into_inner(self) -> Length {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;

    /// The published values come from Table I (geopotential altitude) of the
    /// U.S. Standard Atmosphere, 1976, which is identical to the ISA up to 32 km.
    #[test]
    fn pressure_altitude_matches_the_published_pressures() {
        for (pascals, meters) in [
            (107_477., -500.),
            (101_325., 0.),
            (89_874.6, 1_000.),
            (70_108.5, 3_000.),
            (54_019.9, 5_000.),
            (26_436.3, 10_000.),
        ] {
            let altitude = PressureAltitude::from_pressure(Pressure::from_pascals(pascals));
            assert_abs_diff_eq!(altitude.into_inner().as_meters(), meters, epsilon = 0.1);
        }
    }
}
