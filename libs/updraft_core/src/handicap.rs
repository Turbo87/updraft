use serde::{Deserialize, Deserializer, Serialize};

/// A finite, positive handicap of an aircraft configuration, for example 108.
/// Deserialization fails for other numbers.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Handicap(f64);

impl TryFrom<f64> for Handicap {
    type Error = InvalidHandicap;

    fn try_from(handicap: f64) -> Result<Self, InvalidHandicap> {
        if handicap.is_finite() && handicap > 0. {
            Ok(Self(handicap))
        } else {
            Err(InvalidHandicap)
        }
    }
}

impl<'de> Deserialize<'de> for Handicap {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        f64::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The handicap must be finite and positive")]
pub struct InvalidHandicap;
