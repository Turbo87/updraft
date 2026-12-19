use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashSet;
use std::num::NonZeroU32;
use updraft_units::Length;

/// The water tanks of an aircraft configuration. An empty list means that the
/// configuration has no tanks.
///
/// All tanks have different names, because the name identifies the same tank in
/// all configurations. Uppercase and lowercase letters make no difference. No name
/// is blank, and each capacity is finite and positive. Deserialization fails for
/// other tanks.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct WaterTanks(Vec<WaterTank>);

impl WaterTanks {
    pub fn iter(&self) -> std::slice::Iter<'_, WaterTank> {
        self.0.iter()
    }
}

/// A water tank, or a group of tanks that the pilot fills and dumps together.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WaterTank {
    pub name: String,
    pub capacity_liters: f64,
    /// How the tank dumps in flight, or `null` if the pilot cannot dump it in
    /// flight.
    pub dump: Option<WaterTankDump>,
    /// The distance of the water behind the reference datum, or `null` if it is not known.
    /// It is negative in front of the datum.
    pub arm_meters: Option<f64>,
}

impl WaterTank {
    /// Returns the form of the name that identifies the same tank in all
    /// configurations.
    pub(crate) fn key(&self) -> String {
        Self::key_of(&self.name)
    }

    /// Returns the form of `name` that [`WaterTank::key()`] returns for a tank with
    /// this name.
    pub(crate) fn key_of(name: &str) -> String {
        name.trim().to_lowercase()
    }

    /// Returns the seconds from full to empty for a dump in flight.
    ///
    /// Returns `None` if the pilot cannot dump the tank in flight, or if the time is
    /// not known.
    pub(crate) fn dump_time_seconds(&self) -> Option<f64> {
        Some(self.dump?.time_seconds?.get().into())
    }
}

/// The dump of a [`WaterTank`] in flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WaterTankDump {
    /// The time from full to empty, or `null` if it is not known.
    pub time_seconds: Option<NonZeroU32>,
}

impl<'de> Deserialize<'de> for WaterTanks {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl TryFrom<Vec<WaterTank>> for WaterTanks {
    type Error = InvalidWaterTanks;

    fn try_from(tanks: Vec<WaterTank>) -> Result<Self, InvalidWaterTanks> {
        let mut names = HashSet::new();
        for tank in &tanks {
            let name = tank.key();
            if name.is_empty() {
                return Err(InvalidWaterTanks::MissingName);
            }
            if !names.insert(name) {
                return Err(InvalidWaterTanks::UsedName);
            }
            if !tank.capacity_liters.is_finite() || tank.capacity_liters <= 0. {
                return Err(InvalidWaterTanks::Capacity);
            }
        }
        Ok(Self(tanks))
    }
}

impl TryFrom<&[updraft_aircraft_presets::WaterTank]> for WaterTanks {
    type Error = InvalidWaterTanks;

    fn try_from(tanks: &[updraft_aircraft_presets::WaterTank]) -> Result<Self, InvalidWaterTanks> {
        let tanks = tanks.iter().map(|tank| WaterTank {
            name: tank.name.into(),
            capacity_liters: tank.capacity.as_liters(),
            dump: tank.can_dump_in_flight().then(|| WaterTankDump {
                time_seconds: tank
                    .dump_time
                    .and_then(|time| NonZeroU32::new(time.as_secs().try_into().ok()?)),
            }),
            arm_meters: tank.arm.map(Length::as_meters),
        });
        tanks.collect::<Vec<_>>().try_into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum InvalidWaterTanks {
    #[error("A water tank has no name")]
    MissingName,
    #[error("Two water tanks have the same name")]
    UsedName,
    #[error("The capacity of a water tank must be finite and positive")]
    Capacity,
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_err_eq, assert_ok};
    use serde_json::json;
    use updraft_aircraft_presets::FAMILIES;

    fn tank(name: &str, capacity_liters: f64) -> WaterTank {
        WaterTank {
            name: name.into(),
            capacity_liters,
            dump: None,
            arm_meters: None,
        }
    }

    #[test]
    fn invalid_tanks_are_rejected() {
        for (tanks, error) in [
            (vec![tank(" ", 5.)], InvalidWaterTanks::MissingName),
            (
                vec![tank("Wing", 5.), tank("wing ", 5.)],
                InvalidWaterTanks::UsedName,
            ),
            (vec![tank("Wing", 0.)], InvalidWaterTanks::Capacity),
            (vec![tank("Wing", -5.)], InvalidWaterTanks::Capacity),
            (vec![tank("Wing", f64::NAN)], InvalidWaterTanks::Capacity),
        ] {
            assert_err_eq!(WaterTanks::try_from(tanks), error);
        }
    }

    #[test]
    fn tanks_serialize_to_json_and_back() {
        let json = json!([
            { "name": "Wing", "capacityLiters": 150.0, "dump": { "timeSeconds": 270 }, "armMeters": 0.2 },
            { "name": "Tail", "capacityLiters": 5.5, "dump": { "timeSeconds": null }, "armMeters": 4.1 },
            { "name": "Trim", "capacityLiters": 6.2, "dump": null, "armMeters": null },
        ]);
        let tanks: WaterTanks = assert_ok!(serde_json::from_value(json.clone()));
        assert_eq!(assert_ok!(serde_json::to_value(tanks)), json);

        for (field, value) in [
            ("capacityLiters", json!(0.0)),
            ("dump", json!({ "timeSeconds": 0 })),
        ] {
            let mut invalid = json.clone();
            invalid[0][field] = value;
            assert_err!(serde_json::from_value::<WaterTanks>(invalid));
        }
    }

    #[test]
    fn tanks_of_each_preset_are_valid() {
        let presets = FAMILIES.iter().flat_map(|family| family.presets);
        for preset in presets {
            for configuration in preset.configurations {
                let Some(tanks) = configuration.water_tanks else {
                    continue;
                };
                assert_ok!(
                    WaterTanks::try_from(tanks),
                    "{}/{}",
                    preset.id,
                    configuration.id
                );
            }
        }
    }
}
