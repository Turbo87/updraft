use crate::{IndicatedSpeed, InvalidSpeeds};
use serde::{Deserialize, Deserializer, Serialize};

/// The flap settings of an aircraft configuration. An empty list of settings means
/// that the configuration has no flaps.
///
/// No name is blank, and the mass is finite and positive. Deserialization fails for
/// other flaps. Two settings can have the same name, because the pilot changes one
/// setting at a time.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Flaps {
    /// The total mass of the aircraft at which
    /// [`FlapSetting::best_from_meters_per_second`] is valid, or `null` if it is not
    /// known.
    reference_mass_kilograms: Option<f64>,
    /// The settings in the order in which the pilot sees them. The settings of a
    /// preset start with the setting for the highest speed.
    settings: Vec<FlapSetting>,
}

/// One position of the flap lever and its indicated airspeeds.
///
/// [`Self::best_from_meters_per_second`] is lower than
/// [`Self::max_meters_per_second`]. A missing speed is not known.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FlapSetting {
    /// The label of the setting in the cockpit, for example "+1" or "L".
    name: String,
    /// The lowest speed at which this setting gives the best performance. It depends
    /// on the mass. The setting is the best one up to the next higher best speed of
    /// another setting.
    best_from_meters_per_second: Option<IndicatedSpeed>,
    /// The highest permitted speed V<sub>FE</sub> with this setting. It is the same
    /// for all masses.
    max_meters_per_second: Option<IndicatedSpeed>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FlapsFields {
    reference_mass_kilograms: Option<f64>,
    settings: Vec<FlapSetting>,
}

impl<'de> Deserialize<'de> for Flaps {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        FlapsFields::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl TryFrom<FlapsFields> for Flaps {
    type Error = InvalidFlaps;

    fn try_from(fields: FlapsFields) -> Result<Self, InvalidFlaps> {
        let mass = fields.reference_mass_kilograms;
        if mass.is_some_and(|mass| !mass.is_finite() || mass <= 0.) {
            return Err(InvalidFlaps::Mass);
        }
        for setting in &fields.settings {
            if setting.name.trim().is_empty() {
                return Err(InvalidFlaps::MissingName);
            }
            let speeds = setting
                .best_from_meters_per_second
                .zip(setting.max_meters_per_second);
            if speeds.is_some_and(|(best_from, max)| best_from >= max) {
                return Err(InvalidFlaps::SpeedOrder);
            }
        }
        Ok(Self {
            reference_mass_kilograms: mass,
            settings: fields.settings,
        })
    }
}

impl TryFrom<updraft_aircraft_presets::Flaps> for Flaps {
    type Error = InvalidFlaps;

    fn try_from(flaps: updraft_aircraft_presets::Flaps) -> Result<Self, InvalidFlaps> {
        use updraft_aircraft_presets::Flaps as PresetFlaps;

        let (reference_mass, settings) = match flaps {
            PresetFlaps::None => (None, [].as_slice()),
            PresetFlaps::Settings {
                reference_mass,
                settings,
            } => (reference_mass, settings),
        };
        let settings = settings.iter().map(|setting| {
            Ok(FlapSetting {
                name: setting.name.into(),
                best_from_meters_per_second: setting
                    .switch_speed
                    .map(TryInto::try_into)
                    .transpose()?,
                max_meters_per_second: setting.max_speed.map(TryInto::try_into).transpose()?,
            })
        });
        let fields = FlapsFields {
            reference_mass_kilograms: reference_mass.map(|mass| mass.as_kilograms()),
            settings: settings.collect::<Result<_, InvalidFlaps>>()?,
        };
        fields.try_into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum InvalidFlaps {
    #[error("A flap setting has no name")]
    MissingName,
    #[error("The mass for the flap speeds must be finite and positive")]
    Mass,
    #[error("The best speeds of a flap setting must start below its maximum speed")]
    SpeedOrder,
    #[error(transparent)]
    Speed(#[from] InvalidSpeeds),
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};
    use serde_json::json;
    use updraft_aircraft_presets::FAMILIES;

    #[test]
    fn flaps_serialize_to_json_and_back() {
        let json = json!({
            "referenceMassKilograms": 448.0,
            "settings": [
                { "name": "1", "bestFromMetersPerSecond": 50.0, "maxMetersPerSecond": 77.0 },
                { "name": "1", "bestFromMetersPerSecond": 33.0, "maxMetersPerSecond": null },
                { "name": "L", "bestFromMetersPerSecond": null, "maxMetersPerSecond": 44.0 },
            ],
        });
        let flaps: Flaps = assert_ok!(serde_json::from_value(json.clone()));
        assert_eq!(assert_ok!(serde_json::to_value(flaps)), json);

        for (pointer, value) in [
            ("/referenceMassKilograms", json!(0.0)),
            ("/referenceMassKilograms", json!(-5.0)),
            ("/settings/0/name", json!(" ")),
            ("/settings/0/bestFromMetersPerSecond", json!(0.0)),
            ("/settings/0/maxMetersPerSecond", json!(0.0)),
            ("/settings/0/maxMetersPerSecond", json!(50.0)),
        ] {
            let mut invalid = json.clone();
            *invalid.pointer_mut(pointer).expect("the value exists") = value;
            assert_err!(serde_json::from_value::<Flaps>(invalid), "{pointer}");
        }
    }

    #[test]
    fn flaps_of_each_preset_are_valid() {
        let presets = FAMILIES.iter().flat_map(|family| family.presets);
        for preset in presets {
            for configuration in preset.configurations {
                if let Some(flaps) = configuration.flaps {
                    assert_ok!(Flaps::try_from(flaps), "{}/{}", preset.id, configuration.id);
                }
            }
        }
    }
}
