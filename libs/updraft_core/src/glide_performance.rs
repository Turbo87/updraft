use crate::{AircraftProfiles, Water};
use serde::{Deserialize, Serialize};
use updraft_polar::GlidePolar;
use updraft_units::{Mass, Speed};

/// A finite, nonnegative MacCready value in metres per second.
///
/// The default is 1.0 m/s, because 0 gives the most optimistic arrival heights.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct MacCready(f64);

impl Default for MacCready {
    fn default() -> Self {
        Self(1.)
    }
}

impl MacCready {
    /// Creates a calculated value. It must be finite and nonnegative.
    pub(crate) fn calculated(meters_per_second: f64) -> Self {
        Self(meters_per_second)
    }

    /// Returns the value with one decimal. More decimals of a calculated value would only cause more changes of all
    /// arrival heights.
    pub(crate) fn rounded(self) -> Self {
        Self((self.0 * 10.).round() / 10.)
    }

    pub fn meters_per_second(self) -> f64 {
        self.0
    }
}

impl<'de> Deserialize<'de> for MacCready {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        f64::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl TryFrom<f64> for MacCready {
    type Error = InvalidMacCready;

    fn try_from(meters_per_second: f64) -> Result<Self, Self::Error> {
        if meters_per_second.is_finite() && meters_per_second >= 0.0 {
            Ok(Self(meters_per_second))
        } else {
            Err(InvalidMacCready)
        }
    }
}

/// What sets the MacCready value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum MacCreadySource {
    /// The pilot.
    Manual,
    /// The climb average of the flight.
    Climbs,
    /// The height above the glide path to the finish of the task.
    FinalGlide,
}

#[derive(Debug, thiserror::Error)]
#[error("MacCready must be finite and nonnegative")]
pub struct InvalidMacCready;

/// The percentage of clean performance lost, from zero to below 100.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Bugs(f64);

impl<'de> Deserialize<'de> for Bugs {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        f64::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl TryFrom<f64> for Bugs {
    type Error = InvalidBugs;

    fn try_from(percent: f64) -> Result<Self, Self::Error> {
        if (0.0..100.0).contains(&percent) {
            Ok(Self(percent))
        } else {
            Err(InvalidBugs)
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("Bugs must be between 0% and less than 100%")]
pub struct InvalidBugs;

/// The values of the day that change the glide performance.
///
/// [`crate::ValuesOfTheDay`] stores them across a restart.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GlidePerformance {
    pub mac_cready: MacCready,
    pub bugs: Bugs,
    pub water: Water,
}

impl GlidePerformance {
    /// Returns the polar of the active configuration with the current mass and bugs.
    ///
    /// `takeoff_mass` is `None` if it is not known. [`Self::flying_mass()`] then
    /// estimates the mass.
    ///
    /// Returns `None` if the active configuration has no polar.
    pub fn glide_polar(
        &self,
        aircraft: &AircraftProfiles,
        takeoff_mass: Option<Mass>,
    ) -> Option<GlidePolar> {
        let polar = aircraft.active_polar()?;
        let mass = self.flying_mass(Some(polar), takeoff_mass)?;
        Some(polar.with_total_mass(mass).with_bugs(self.bugs.0 / 100.0))
    }

    /// Returns the takeoff mass. Without it, this returns the reference mass of the polar
    /// plus the water.
    ///
    /// One liter of water has a mass of 1 kg.
    ///
    /// Returns `None` without a takeoff mass and a polar.
    fn flying_mass(&self, polar: Option<GlidePolar>, takeoff_mass: Option<Mass>) -> Option<Mass> {
        takeoff_mass.or_else(|| {
            let water = Mass::from_kilograms(self.water.total());
            Some(polar?.reference_mass() + water)
        })
    }

    /// Returns the values with the figures that they give for the active configuration.
    ///
    /// `takeoff_mass` is `None` if it is not known. `dump_running` tells whether a dump
    /// reduces the water.
    pub fn published(
        &self,
        aircraft: &AircraftProfiles,
        takeoff_mass: Option<Mass>,
        dump_running: bool,
        mac_cready_source: MacCreadySource,
    ) -> PublishedGlidePerformance {
        let polar = self.glide_polar(aircraft, takeoff_mass);
        let mac_cready = Speed::from_meters_per_second(self.mac_cready.0);
        let cruise = polar.map(|polar| {
            let speed = polar.speed_to_fly(mac_cready, Speed::ZERO, Speed::ZERO);
            (speed, polar.glide_ratio(speed))
        });
        let wing_loading = self
            .flying_mass(aircraft.active_polar(), takeoff_mass)
            .zip(aircraft.active_wing_area())
            .map(|(mass, area)| mass.as_kilograms() / area.square_meters());
        let tanks = aircraft.active_water_tanks();
        let water = tanks.iter().map(|tank| PublishedTankWater {
            name: tank.name.clone(),
            capacity_liters: tank.capacity_liters,
            liters: self.water.in_tank(tank),
        });
        let dump = self.water.remaining_dump_seconds(&tanks);
        PublishedGlidePerformance {
            mac_cready: self.mac_cready,
            mac_cready_source,
            bugs: self.bugs,
            water: water.collect(),
            dump: dump.map(|remaining_seconds| PublishedWaterDump {
                running: dump_running,
                remaining_seconds,
            }),
            speed_to_fly_meters_per_second: cruise.map(|(speed, _)| speed.as_meters_per_second()),
            glide_ratio: cruise.map(|(_, glide_ratio)| glide_ratio),
            wing_loading_kilograms_per_square_meter: wing_loading,
        }
    }
}

/// The [`GlidePerformance`] as the core publishes it, with the figures for the
/// active configuration.
///
/// The figures use the polar with the current mass and bugs, in still air. They
/// are `null` if the active configuration has no polar.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PublishedGlidePerformance {
    pub mac_cready: MacCready,
    pub mac_cready_source: MacCreadySource,
    pub bugs: Bugs,
    /// The water in each tank of the active configuration. It is empty if the
    /// configuration has no tanks, or if its tanks are not known.
    pub water: Vec<PublishedTankWater>,
    /// The dump of the water in flight, or `null` if no tank of the active
    /// configuration has a dump time.
    pub dump: Option<PublishedWaterDump>,
    /// The MacCready speed to fly.
    pub speed_to_fly_meters_per_second: Option<f64>,
    /// The glide ratio at the speed to fly.
    pub glide_ratio: Option<f64>,
    /// The takeoff mass divided by the wing area. Without a takeoff mass, it uses the
    /// reference mass of the polar plus the water, and is `null` without a polar. It is
    /// also `null` without a wing area.
    pub wing_loading_kilograms_per_square_meter: Option<f64>,
}

/// The water in one tank of the active configuration.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PublishedTankWater {
    pub name: String,
    pub capacity_liters: f64,
    pub liters: f64,
}

/// The estimated dump of the water in flight.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PublishedWaterDump {
    pub running: bool,
    /// The time that a dump needs from now until the last tank with a dump time is
    /// empty. It is zero if all these tanks are empty.
    pub remaining_seconds: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_none, assert_ok, assert_some, assert_some_eq};

    fn example_aircraft() -> AircraftProfiles {
        let id = uuid::Uuid::nil();
        AircraftProfiles::example(crate::AircraftId(id), crate::AircraftConfigurationId(id))
    }

    fn water(liters: f64) -> Water {
        assert_ok!(serde_json::from_value(
            serde_json::json!({ "wing": liters })
        ))
    }

    #[test]
    fn published_figures_follow_mac_cready_bugs_and_water() {
        let aircraft = example_aircraft();
        let performance = GlidePerformance {
            mac_cready: assert_ok!(MacCready::try_from(0.0)),
            ..GlidePerformance::default()
        };
        let dry = performance.published(&aircraft, None, false, MacCreadySource::Manual);
        let polar = assert_some!(performance.glide_polar(&aircraft, None));
        assert_some_eq!(
            dry.speed_to_fly_meters_per_second,
            polar.best_glide_speed().as_meters_per_second()
        );
        assert_some_eq!(dry.glide_ratio, polar.best_glide_ratio());
        assert_some_eq!(dry.wing_loading_kilograms_per_square_meter, 346.5 / 10.5);

        let performance = GlidePerformance {
            mac_cready: assert_ok!(MacCready::try_from(1.5)),
            bugs: assert_ok!(Bugs::try_from(10.0)),
            water: water(100.5),
        };
        let published = performance.published(&aircraft, None, false, MacCreadySource::Manual);
        let polar = assert_some!(performance.glide_polar(&aircraft, None));
        let speed =
            polar.speed_to_fly(Speed::from_meters_per_second(1.5), Speed::ZERO, Speed::ZERO);
        assert_some_eq!(
            published.speed_to_fly_meters_per_second,
            speed.as_meters_per_second()
        );
        assert_some_eq!(published.glide_ratio, polar.glide_ratio(speed));
        assert_some_eq!(
            published.wing_loading_kilograms_per_square_meter,
            447. / 10.5
        );
    }

    #[test]
    fn missing_polar_or_wing_area_leaves_out_the_published_figures() {
        let id = uuid::Uuid::nil();
        let mut aircraft = serde_json::json!({
            "activeAircraftId": id,
            "activeConfigurationId": id,
            "aircraft": [{
                "id": id,
                "registration": "D-1111",
                "presetId": null,
                "configurations": [{
                    "id": id,
                    "presetConfigurationId": null,
                    "wingArea": 10.5,
                }],
            }],
        });
        let profiles: AircraftProfiles = assert_ok!(serde_json::from_value(aircraft.clone()));
        let published =
            GlidePerformance::default().published(&profiles, None, false, MacCreadySource::Manual);
        assert_none!(published.speed_to_fly_meters_per_second);
        assert_none!(published.glide_ratio);
        assert_none!(published.wing_loading_kilograms_per_square_meter);
        let mass = Some(Mass::from_kilograms(420.));
        let published =
            GlidePerformance::default().published(&profiles, mass, false, MacCreadySource::Manual);
        assert_none!(published.glide_ratio);
        assert_some_eq!(published.wing_loading_kilograms_per_square_meter, 40.);

        let configuration = &mut aircraft["aircraft"][0]["configurations"][0];
        configuration["wingArea"] = serde_json::Value::Null;
        configuration["polar"] = assert_ok!(serde_json::to_value(assert_some!(
            example_aircraft().published().aircraft[0].configurations[0].polar
        )))["values"]
            .clone();
        let profiles: AircraftProfiles = assert_ok!(serde_json::from_value(aircraft));
        let published =
            GlidePerformance::default().published(&profiles, None, false, MacCreadySource::Manual);
        assert_some!(published.speed_to_fly_meters_per_second);
        assert_some!(published.glide_ratio);
        assert_none!(published.wing_loading_kilograms_per_square_meter);
    }

    #[test]
    fn water_adds_its_mass_to_the_reference_mass() {
        let performance = GlidePerformance {
            water: water(100.5),
            ..GlidePerformance::default()
        };
        let polar = assert_some!(performance.glide_polar(&example_aircraft(), None));
        assert_eq!(polar.reference_mass().as_kilograms(), 346.5);
        assert_eq!(polar.total_mass().as_kilograms(), 447.);
    }

    #[test]
    fn bugs_reduce_the_performance() {
        let aircraft = example_aircraft();
        let clean = assert_some!(GlidePerformance::default().glide_polar(&aircraft, None));
        assert_eq!(clean.bugs(), 0.0);
        let performance = GlidePerformance {
            bugs: assert_ok!(Bugs::try_from(10.0)),
            ..GlidePerformance::default()
        };
        let dirty = assert_some!(performance.glide_polar(&aircraft, None));
        approx::assert_abs_diff_eq!(
            dirty.best_glide_ratio(),
            clean.best_glide_ratio() * 0.9,
            epsilon = 1e-12
        );
    }

    #[test]
    fn bugs_reject_invalid_percentages() {
        for percent in [-1.0, 100.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_err!(Bugs::try_from(percent));
        }
        assert_ok!(Bugs::try_from(0.0));
        assert_ok!(Bugs::try_from(99.9));
    }

    #[test]
    fn maccready_accepts_only_finite_nonnegative_values() {
        assert_eq!(MacCready::default().0, 1.0);
        for value in [0.0, 1.5, f64::MAX] {
            assert_eq!(assert_ok!(MacCready::try_from(value)).0, value);
        }
        for value in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_err!(MacCready::try_from(value));
        }
    }
}
