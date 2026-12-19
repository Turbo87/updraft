use serde::{Deserialize, Deserializer, Serialize};
use updraft_units::Mass;

/// A finite mass above zero, in kilograms. Deserialization fails for other
/// numbers.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct PositiveMass(pub(crate) f64);

impl From<PositiveMass> for Mass {
    fn from(mass: PositiveMass) -> Self {
        Self::from_kilograms(mass.0)
    }
}

impl TryFrom<f64> for PositiveMass {
    type Error = InvalidPositiveMass;

    fn try_from(kilograms: f64) -> Result<Self, InvalidPositiveMass> {
        if kilograms.is_finite() && kilograms > 0. {
            Ok(Self(kilograms))
        } else {
            Err(InvalidPositiveMass)
        }
    }
}

impl<'de> Deserialize<'de> for PositiveMass {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        f64::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The mass must be finite and above zero")]
pub struct InvalidPositiveMass;
