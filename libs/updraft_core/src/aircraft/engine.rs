use serde::{Deserialize, Deserializer, Serialize};
use updraft_aircraft_presets as presets;
use updraft_units::{Length, Volume};

/// The use and the drive of the engine of an aircraft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Engine {
    /// The aircraft has no engine.
    None,
    /// The engine can extend a flight, but it cannot launch the aircraft.
    Sustainer { drive: Drive },
    /// The engine can launch the aircraft.
    SelfLaunch { drive: Drive },
}

impl Engine {
    /// Returns the density of the fuel in kilograms per liter.
    ///
    /// Returns `None` without an engine and for an electric engine, because they need no
    /// fuel.
    pub fn fuel_density(self) -> Option<f64> {
        let (Self::Sustainer { drive } | Self::SelfLaunch { drive }) = self else {
            return None;
        };
        match drive {
            // Flight and maintenance manual Apis Bee, edition A01 of November 2014, page 58
            Drive::Petrol => Some(0.76),
            Drive::Electric => None,
            // "ASW 27-J installation", page 2
            Drive::Jet => Some(0.8),
        }
    }
}

/// The drive of an [`Engine`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum Drive {
    Petrol,
    /// An electric motor, for example a front electric sustainer (FES). Its batteries are
    /// [`Equipment`](crate::Equipment) and not fuel.
    Electric,
    Jet,
}

impl From<presets::Engine> for Engine {
    fn from(engine: presets::Engine) -> Self {
        match engine {
            presets::Engine::None => Self::None,
            presets::Engine::Sustainer(drive) => Self::Sustainer {
                drive: drive.into(),
            },
            presets::Engine::SelfLaunch(drive) => Self::SelfLaunch {
                drive: drive.into(),
            },
        }
    }
}

impl From<presets::Drive> for Drive {
    fn from(drive: presets::Drive) -> Self {
        match drive {
            presets::Drive::Petrol => Self::Petrol,
            presets::Drive::Electric => Self::Electric,
            presets::Drive::Jet => Self::Jet,
        }
    }
}

/// The known values for the fuel of a petrol or jet engine.
///
/// The values do not depend on the [`Engine`], so they stay after a change of the engine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase", default)]
pub struct Fuel {
    /// The usable capacity of all fuel tanks together.
    pub capacity_liters: Option<PositiveVolume>,
    pub consumption_liters_per_hour: Option<PositiveVolume>,
    /// The distance of the fuel behind the reference datum. It is negative for fuel in
    /// front of the datum.
    pub arm_meters: Option<f64>,
}

impl Fuel {
    /// Returns these values with the missing values from `preset`.
    pub fn or(self, preset: Self) -> Self {
        Self {
            capacity_liters: self.capacity_liters.or(preset.capacity_liters),
            consumption_liters_per_hour: self
                .consumption_liters_per_hour
                .or(preset.consumption_liters_per_hour),
            arm_meters: self.arm_meters.or(preset.arm_meters),
        }
    }
}

impl From<presets::Fuel> for Fuel {
    fn from(fuel: presets::Fuel) -> Self {
        let volume = |volume: Volume| PositiveVolume::try_from(volume.as_liters()).ok();
        Self {
            capacity_liters: fuel.capacity.and_then(volume),
            consumption_liters_per_hour: fuel.consumption_per_hour.and_then(volume),
            arm_meters: fuel.arm.map(Length::as_meters),
        }
    }
}

/// A finite volume above zero, in liters. Deserialization fails for other numbers.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct PositiveVolume(pub(crate) f64);

impl TryFrom<f64> for PositiveVolume {
    type Error = InvalidPositiveVolume;

    fn try_from(liters: f64) -> Result<Self, InvalidPositiveVolume> {
        if liters.is_finite() && liters > 0. {
            Ok(Self(liters))
        } else {
            Err(InvalidPositiveVolume)
        }
    }
}

impl<'de> Deserialize<'de> for PositiveVolume {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        f64::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The volume must be finite and above zero")]
pub struct InvalidPositiveVolume;

/// A finite, nonnegative amount of fuel in liters. Deserialization fails for other
/// numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct FuelAmount(pub(crate) f64);

impl<'de> Deserialize<'de> for FuelAmount {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        f64::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl FuelAmount {
    /// Returns the amount that fits into the fuel tanks. Without a known capacity, there is
    /// no fuel.
    pub(crate) fn at_most(self, capacity: Option<PositiveVolume>) -> Self {
        Self(self.0.min(capacity.map_or(0., |capacity| capacity.0)))
    }
}

impl TryFrom<f64> for FuelAmount {
    type Error = InvalidFuelAmount;

    fn try_from(liters: f64) -> Result<Self, InvalidFuelAmount> {
        if liters.is_finite() && liters >= 0. {
            Ok(Self(liters))
        } else {
            Err(InvalidFuelAmount)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The amount of fuel must be finite and nonnegative")]
pub struct InvalidFuelAmount;
