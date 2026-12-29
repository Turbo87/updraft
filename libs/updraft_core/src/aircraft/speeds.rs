use serde::{Deserialize, Deserializer, Serialize};
use updraft_aircraft_presets::PresetConfiguration;
use updraft_polar::isa_density_ratio;
use updraft_units::{Length, PressureAltitude, Speed};

/// The altitude up to which the never-exceed speed is constant when no other
/// altitude is known.
const DEFAULT_CONSTANT_VNE_ALTITUDE: PressureAltitude =
    PressureAltitude::new(Length::from_meters(2000.));

/// The speeds of an aircraft configuration. A missing speed is not known.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase", default)]
pub struct AircraftSpeeds {
    pub stall_speed: Option<StallSpeed>,
    pub min_approach: Option<IndicatedSpeed>,
    /// The rough-air speed V<sub>RA</sub>.
    pub vra: Option<IndicatedSpeed>,
    /// The maneuvering speed V<sub>A</sub>. Without this value, it is equal to
    /// [`Self::vra`].
    pub va: Option<IndicatedSpeed>,
    pub vne: Option<Vne>,
    pub max_winch_launch: Option<IndicatedSpeed>,
    pub max_aerotow: Option<IndicatedSpeed>,
    /// The maximum speed to extend or retract the landing gear.
    pub max_landing_gear: Option<IndicatedSpeed>,
    /// The maximum speed to extend the airbrakes.
    pub max_airbrake: Option<IndicatedSpeed>,
}

impl AircraftSpeeds {
    /// Fills each missing speed with the speed from `other`.
    pub fn or(self, other: Self) -> Self {
        Self {
            stall_speed: self.stall_speed.or(other.stall_speed),
            min_approach: self.min_approach.or(other.min_approach),
            vra: self.vra.or(other.vra),
            va: self.va.or(other.va),
            vne: self.vne.or(other.vne),
            max_winch_launch: self.max_winch_launch.or(other.max_winch_launch),
            max_aerotow: self.max_aerotow.or(other.max_aerotow),
            max_landing_gear: self.max_landing_gear.or(other.max_landing_gear),
            max_airbrake: self.max_airbrake.or(other.max_airbrake),
        }
    }

    pub fn speed_mut(&mut self, kind: SpeedKind) -> &mut Option<IndicatedSpeed> {
        match kind {
            SpeedKind::MinApproach => &mut self.min_approach,
            SpeedKind::Vra => &mut self.vra,
            SpeedKind::Va => &mut self.va,
            SpeedKind::MaxWinchLaunch => &mut self.max_winch_launch,
            SpeedKind::MaxAerotow => &mut self.max_aerotow,
            SpeedKind::MaxLandingGear => &mut self.max_landing_gear,
            SpeedKind::MaxAirbrake => &mut self.max_airbrake,
        }
    }
}

impl From<&PresetConfiguration> for AircraftSpeeds {
    fn from(preset: &PresetConfiguration) -> Self {
        let speed = |speed: Option<Speed>| IndicatedSpeed::try_from(speed?).ok();
        Self {
            stall_speed: preset.stall_speed.and_then(|stall| stall.try_into().ok()),
            min_approach: speed(preset.min_approach_speed),
            vra: speed(preset.vra),
            va: speed(preset.va),
            vne: preset.vne.and_then(|vne| vne.try_into().ok()),
            max_winch_launch: speed(preset.max_winch_launch_speed),
            max_aerotow: speed(preset.max_aerotow_speed),
            max_landing_gear: speed(preset.max_landing_gear_speed),
            max_airbrake: speed(preset.max_airbrake_speed),
        }
    }
}

/// The speeds of [`AircraftSpeeds`] that have no other values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum SpeedKind {
    MinApproach,
    Vra,
    Va,
    MaxWinchLaunch,
    MaxAerotow,
    MaxLandingGear,
    MaxAirbrake,
}

/// A finite, positive indicated airspeed in meters per second. Deserialization
/// fails for other numbers.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct IndicatedSpeed(f64);

impl TryFrom<Speed> for IndicatedSpeed {
    type Error = InvalidSpeeds;

    fn try_from(speed: Speed) -> Result<Self, InvalidSpeeds> {
        let meters_per_second = speed.as_meters_per_second();
        if meters_per_second.is_finite() && meters_per_second > 0. {
            Ok(Self(meters_per_second))
        } else {
            Err(InvalidSpeeds::Speed)
        }
    }
}

impl<'de> Deserialize<'de> for IndicatedSpeed {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Speed::from_meters_per_second(f64::deserialize(deserializer)?)
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

/// The stall speed and the mass at which it is valid.
///
/// The mass is finite and positive. Deserialization fails for other masses.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct StallSpeed {
    speed_meters_per_second: IndicatedSpeed,
    /// The total mass of the aircraft, or `null` if it is not known.
    mass_kilograms: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StallSpeedFields {
    speed_meters_per_second: IndicatedSpeed,
    mass_kilograms: Option<f64>,
}

impl<'de> Deserialize<'de> for StallSpeed {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        StallSpeedFields::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl TryFrom<StallSpeedFields> for StallSpeed {
    type Error = InvalidSpeeds;

    fn try_from(fields: StallSpeedFields) -> Result<Self, InvalidSpeeds> {
        let mass = fields.mass_kilograms;
        if mass.is_some_and(|mass| !mass.is_finite() || mass <= 0.) {
            return Err(InvalidSpeeds::Mass);
        }
        Ok(Self {
            speed_meters_per_second: fields.speed_meters_per_second,
            mass_kilograms: mass,
        })
    }
}

impl TryFrom<updraft_aircraft_presets::StallSpeed> for StallSpeed {
    type Error = InvalidSpeeds;

    fn try_from(stall: updraft_aircraft_presets::StallSpeed) -> Result<Self, InvalidSpeeds> {
        let fields = StallSpeedFields {
            speed_meters_per_second: stall.speed.try_into()?,
            mass_kilograms: stall.mass.map(|mass| mass.as_kilograms()),
        };
        fields.try_into()
    }
}

/// The never-exceed speed V<sub>NE</sub> and its decrease with altitude.
///
/// All altitudes are pressure altitudes. The altitudes of the table are finite,
/// above the altitude of the constant speed, and in ascending order.
/// Deserialization fails for other altitudes.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Vne {
    /// The speed at low altitude.
    speed_meters_per_second: IndicatedSpeed,
    /// The altitude up to which the speed is constant. `null` means that it is not
    /// known. Updraft then uses 2000 m.
    constant_up_to_meters: Option<f64>,
    /// The speeds above this altitude. The table is empty when Updraft calculates
    /// the speeds with a constant true airspeed.
    table: Vec<VneLimit>,
}

/// The never-exceed speed at one altitude.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct VneLimit {
    pub altitude_meters: f64,
    pub speed_meters_per_second: IndicatedSpeed,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct VneFields {
    speed_meters_per_second: IndicatedSpeed,
    constant_up_to_meters: Option<f64>,
    table: Vec<VneLimit>,
}

impl Vne {
    /// Returns the speed at low altitude.
    pub fn speed(&self) -> Speed {
        Speed::from_meters_per_second(self.speed_meters_per_second.0)
    }

    /// Calculates the speeds at these altitudes, without the own table.
    ///
    /// The true airspeed stays constant above the altitude of the constant speed.
    /// The calculation uses the density of the ISA. The result contains only the
    /// altitudes above the altitude of the constant speed.
    pub fn calculated_table(&self, altitudes_meters: &[f64]) -> Vec<VneLimit> {
        let constant_up_to = Self::constant_up_to(self.constant_up_to_meters);
        let density = isa_density_ratio(constant_up_to);
        let altitudes = altitudes_meters.iter().copied();
        let altitudes = altitudes.filter(|altitude| *altitude > constant_up_to.as_meters());
        let limits = altitudes.map(|altitude_meters| {
            let density = isa_density_ratio(Length::from_meters(altitude_meters)) / density;
            let speed = self.speed_meters_per_second.0 * density.sqrt();
            VneLimit {
                altitude_meters,
                speed_meters_per_second: IndicatedSpeed(speed),
            }
        });
        limits.collect()
    }

    fn constant_up_to(constant_up_to_meters: Option<f64>) -> Length {
        match constant_up_to_meters {
            Some(meters) => Length::from_meters(meters),
            None => DEFAULT_CONSTANT_VNE_ALTITUDE.into_inner(),
        }
    }
}

impl<'de> Deserialize<'de> for Vne {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        VneFields::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl TryFrom<VneFields> for Vne {
    type Error = InvalidSpeeds;

    fn try_from(fields: VneFields) -> Result<Self, InvalidSpeeds> {
        let constant_up_to = Self::constant_up_to(fields.constant_up_to_meters).as_meters();
        if !constant_up_to.is_finite() || constant_up_to < 0. {
            return Err(InvalidSpeeds::Altitude);
        }
        let mut previous = constant_up_to;
        for limit in &fields.table {
            if !limit.altitude_meters.is_finite() || limit.altitude_meters <= previous {
                return Err(InvalidSpeeds::Altitude);
            }
            previous = limit.altitude_meters;
        }
        Ok(Self {
            speed_meters_per_second: fields.speed_meters_per_second,
            constant_up_to_meters: fields.constant_up_to_meters,
            table: fields.table,
        })
    }
}

impl TryFrom<updraft_aircraft_presets::Vne> for Vne {
    type Error = InvalidSpeeds;

    fn try_from(vne: updraft_aircraft_presets::Vne) -> Result<Self, InvalidSpeeds> {
        let meters = |altitude: PressureAltitude| altitude.into_inner().as_meters();
        let table = vne.table.iter().map(|&(altitude, speed)| {
            Ok(VneLimit {
                altitude_meters: meters(altitude),
                speed_meters_per_second: speed.try_into()?,
            })
        });
        let fields = VneFields {
            speed_meters_per_second: vne.speed.try_into()?,
            constant_up_to_meters: vne.constant_up_to.map(meters),
            table: table.collect::<Result<_, InvalidSpeeds>>()?,
        };
        fields.try_into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum InvalidSpeeds {
    #[error("A speed must be finite and positive")]
    Speed,
    #[error("The mass for the stall speed must be finite and positive")]
    Mass,
    #[error("The altitudes for the never-exceed speed must be finite and in ascending order")]
    Altitude,
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};
    use serde_json::json;
    use updraft_aircraft_presets::FAMILIES;

    #[test]
    fn speeds_serialize_to_json_and_back() {
        let json = json!({
            "stallSpeed": { "speedMetersPerSecond": 19.0, "massKilograms": 384.0 },
            "minApproach": 25.0,
            "vra": 52.5,
            "va": null,
            "vne": {
                "speedMetersPerSecond": 77.5,
                "constantUpToMeters": null,
                "table": [
                    { "altitudeMeters": 3000.0, "speedMetersPerSecond": 74.0 },
                    { "altitudeMeters": 4000.0, "speedMetersPerSecond": 70.0 },
                ],
            },
            "maxWinchLaunch": 39.0,
            "maxAerotow": null,
            "maxLandingGear": null,
            "maxAirbrake": null,
        });
        let speeds: AircraftSpeeds = assert_ok!(serde_json::from_value(json.clone()));
        assert_eq!(assert_ok!(serde_json::to_value(speeds)), json);

        for (pointer, value) in [
            ("/minApproach", json!(0.0)),
            ("/minApproach", json!(-5.0)),
            ("/stallSpeed/massKilograms", json!(0.0)),
            ("/vne/speedMetersPerSecond", json!(0.0)),
            ("/vne/constantUpToMeters", json!(-1.0)),
            ("/vne/constantUpToMeters", json!(3000.0)),
            // The altitude of the constant speed is 2000 m by default.
            ("/vne/table/0/altitudeMeters", json!(2000.0)),
            ("/vne/table/1/altitudeMeters", json!(3000.0)),
            ("/vne/table/1/speedMetersPerSecond", json!(0.0)),
        ] {
            let mut invalid = json.clone();
            *invalid.pointer_mut(pointer).expect("the value exists") = value;
            assert_err!(
                serde_json::from_value::<AircraftSpeeds>(invalid),
                "{pointer}"
            );
        }
    }

    fn vne(constant_up_to_meters: Option<f64>) -> Vne {
        assert_ok!(serde_json::from_value(json!({
            "speedMetersPerSecond": 270.0 / 3.6,
            "constantUpToMeters": constant_up_to_meters,
            "table": [],
        })))
    }

    /// Returns the altitudes in meters and the rounded speeds in km/h.
    fn calculated_table(vne: &Vne, altitudes: &[f64]) -> Vec<(f64, f64)> {
        let table = vne.calculated_table(altitudes).into_iter();
        table
            .map(|limit| {
                let speed = Speed::from_meters_per_second(limit.speed_meters_per_second.0);
                (
                    limit.altitude_meters,
                    speed.as_kilometers_per_hour().round(),
                )
            })
            .collect()
    }

    #[test]
    fn calculated_vne_has_a_constant_true_airspeed() {
        // The density in the ICAO standard atmosphere is 1.00655 kg/m³ at 2000 m and
        // 0.66011 kg/m³ at 6000 m. The square root of their ratio is 0.8098.
        let altitudes = [1000., 2000., 3000., 4000., 5000., 6000.];
        let expected = [(3000., 257.), (4000., 244.), (5000., 231.), (6000., 219.)];
        assert_eq!(calculated_table(&vne(Some(2000.)), &altitudes), expected);
        assert_eq!(calculated_table(&vne(None), &altitudes), expected);
        assert_eq!(calculated_table(&vne(Some(6000.)), &altitudes), []);
    }

    #[test]
    fn each_speed_of_each_preset_is_valid() {
        let presets = FAMILIES.iter().flat_map(|family| family.presets);
        for preset in presets {
            for configuration in preset.configurations {
                let id = format!("{}/{}", preset.id, configuration.id);
                let mut speeds = AircraftSpeeds::from(configuration);
                assert_eq!(
                    speeds.stall_speed.is_some(),
                    configuration.stall_speed.is_some(),
                    "{id}"
                );
                assert_eq!(speeds.vne.is_some(), configuration.vne.is_some(), "{id}");
                for (kind, speed) in [
                    (SpeedKind::MinApproach, configuration.min_approach_speed),
                    (SpeedKind::Vra, configuration.vra),
                    (SpeedKind::Va, configuration.va),
                    (
                        SpeedKind::MaxWinchLaunch,
                        configuration.max_winch_launch_speed,
                    ),
                    (SpeedKind::MaxAerotow, configuration.max_aerotow_speed),
                    (
                        SpeedKind::MaxLandingGear,
                        configuration.max_landing_gear_speed,
                    ),
                    (SpeedKind::MaxAirbrake, configuration.max_airbrake_speed),
                ] {
                    assert_eq!(
                        speeds.speed_mut(kind).map(|speed| speed.0),
                        speed.map(Speed::as_meters_per_second),
                        "{id} {kind:?}"
                    );
                }
            }
        }
    }
}
