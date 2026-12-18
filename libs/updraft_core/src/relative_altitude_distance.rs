use serde::{Deserialize, Serialize};

/// The distance in meters up to which traffic labels show the altitude
/// relative to the own altitude, from 0 m to 1,852,000 m (1000 NM).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct RelativeAltitudeDistance(f64);

// Construction excludes NaN, so equality is reflexive.
impl Eq for RelativeAltitudeDistance {}

impl<'de> Deserialize<'de> for RelativeAltitudeDistance {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        f64::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl RelativeAltitudeDistance {
    /// 1000 of the longest distance unit, the nautical mile.
    const MAX_METERS: f64 = 1_852_000.0;

    pub fn meters(self) -> f64 {
        self.0
    }
}

impl Default for RelativeAltitudeDistance {
    fn default() -> Self {
        Self(10_000.0)
    }
}

impl TryFrom<f64> for RelativeAltitudeDistance {
    type Error = InvalidRelativeAltitudeDistance;

    fn try_from(meters: f64) -> Result<Self, Self::Error> {
        if (0.0..=Self::MAX_METERS).contains(&meters) {
            Ok(Self(meters))
        } else {
            Err(InvalidRelativeAltitudeDistance)
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("Relative altitude distance must be from 0 to 1852000 meters")]
pub struct InvalidRelativeAltitudeDistance;

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};

    #[test]
    fn distance_accepts_up_to_1000_nautical_miles() {
        for meters in [0.0, 9_260.5, 1_852_000.0] {
            let distance = assert_ok!(RelativeAltitudeDistance::try_from(meters));
            assert_eq!(distance.meters(), meters);
        }
    }

    #[test]
    fn distance_rejects_negative_too_large_and_nonfinite_meters() {
        for meters in [-1.0, 1_852_000.1, f64::NAN, f64::INFINITY] {
            assert_err!(RelativeAltitudeDistance::try_from(meters));
        }
    }
}
