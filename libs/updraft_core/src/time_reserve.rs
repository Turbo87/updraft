use serde::{Deserialize, Serialize};
use std::time::Duration;

/// The time after the minimum time at which the time plan of an AAT ends, from 0 to 30 whole minutes.
///
/// An early finish costs much more speed than a late one, and the prediction is not exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TimeReserve(u8);

impl Default for TimeReserve {
    fn default() -> Self {
        Self(8)
    }
}

impl<'de> Deserialize<'de> for TimeReserve {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        u8::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl TimeReserve {
    pub fn duration(self) -> Duration {
        Duration::from_secs(u64::from(self.0) * 60)
    }
}

impl TryFrom<u8> for TimeReserve {
    type Error = InvalidTimeReserve;

    fn try_from(minutes: u8) -> Result<Self, Self::Error> {
        if minutes <= 30 {
            Ok(Self(minutes))
        } else {
            Err(InvalidTimeReserve)
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("Time reserve must be from 0 to 30 minutes")]
pub struct InvalidTimeReserve;
