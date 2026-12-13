use serde::{Deserialize, Serialize};
use updraft_units::Pressure;

/// The local sea-level pressure setting, from 850 hPa to 1100 hPa.
///
/// The limits contain every recorded sea-level pressure. They reject typing
/// errors and values in inches of mercury.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Qnh(#[cfg_attr(feature = "ts", ts(type = "number"))] Pressure);

impl<'de> Deserialize<'de> for Qnh {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Pressure::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

/// 1013 hPa, the standard pressure as a whole number.
impl Default for Qnh {
    fn default() -> Self {
        Self(Pressure::from_hectopascals(1013.0))
    }
}

impl TryFrom<Pressure> for Qnh {
    type Error = InvalidQnh;

    fn try_from(pressure: Pressure) -> Result<Self, Self::Error> {
        let range = Pressure::from_hectopascals(850.0)..=Pressure::from_hectopascals(1100.0);
        if range.contains(&pressure) {
            Ok(Self(pressure))
        } else {
            Err(InvalidQnh)
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("QNH must be from 850 hPa to 1100 hPa")]
pub struct InvalidQnh;

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok, assert_ok_eq};

    #[test]
    fn default_is_1013_hectopascals() {
        let json = assert_ok!(serde_json::to_string(&Qnh::default()));
        assert_eq!(json, "1013.0");
    }

    #[test]
    fn accepts_850_to_1100_hectopascals() {
        for hectopascals in [850.0, 1008.5, 1100.0] {
            let pressure = Pressure::from_hectopascals(hectopascals);
            assert_eq!(assert_ok!(Qnh::try_from(pressure)).0, pressure);
        }
        for hectopascals in [849.9, 1100.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_err!(Qnh::try_from(Pressure::from_hectopascals(hectopascals)));
        }
    }

    #[test]
    fn deserialization_validates_hectopascals() {
        let qnh = assert_ok!(Qnh::try_from(Pressure::from_hectopascals(1008.0)));
        assert_ok_eq!(serde_json::from_str::<Qnh>("1008"), qnh);
        assert_err!(serde_json::from_str::<Qnh>("29.92"));
    }
}
