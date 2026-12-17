use std::time::Duration;
use updraft_units::{Area, Length, Mass, PressureAltitude, Speed, Volume};

/// The known values of one state of the wing of a [`Preset`](crate::Preset).
///
/// All speeds except the speeds of the polar are indicated airspeeds.
/// All arms are distances from the reference datum of the flight manual.
/// Positive arms are behind the datum.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PresetConfiguration {
    /// The permanent ID. It is unique within the preset.
    pub id: &'static str,
    /// The name of the configuration, for example "18 m".
    ///
    /// A preset with more than one configuration has a name for each of them.
    pub name: Option<&'static str>,
    /// The ID of the aircraft in WeGlide. WeGlide has a separate aircraft for
    /// each span.
    pub weglide_id: Option<u32>,
    /// The glide polar with a clean wing.
    pub polar: Polar,
    /// The wing area.
    pub wing_area: Option<Area>,
    /// The index of the German gliding championship (DMSt). WeGlide uses the
    /// same index.
    pub dmst_index: Option<f64>,
    /// The handicap of the Online Contest (OLC).
    pub olc_handicap: Option<f64>,
    /// The maximum takeoff mass, with water.
    pub max_takeoff_mass: Option<Mass>,
    /// The water tanks. An empty list means that the aircraft has no tanks.
    pub water_tanks: Option<&'static [WaterTank]>,
    /// The stall speed.
    pub stall_speed: Option<StallSpeed>,
    /// The minimum speed for the approach, which is the yellow triangle of
    /// the airspeed indicator.
    pub min_approach_speed: Option<Speed>,
    /// The rough-air speed V<sub>RA</sub>.
    pub vra: Option<Speed>,
    /// The maneuvering speed V<sub>A</sub>.
    pub va: Option<Speed>,
    /// The never-exceed speed V<sub>NE</sub>.
    pub vne: Option<Vne>,
    /// The maximum speed for a winch launch.
    pub max_winch_launch_speed: Option<Speed>,
    /// The maximum speed for an aerotow.
    pub max_aerotow_speed: Option<Speed>,
    /// The maximum speed to extend or retract the landing gear.
    pub max_landing_gear_speed: Option<Speed>,
    /// The maximum speed to extend the airbrakes.
    pub max_airbrake_speed: Option<Speed>,
    /// The flap settings.
    pub flaps: Option<Flaps>,
    /// The limits of the center of gravity in flight.
    pub center_of_gravity_limits: Option<CenterOfGravityLimits>,
    /// The share of the range between the limits that is a caution zone, from 0 to 1.
    ///
    /// The zone ends at the aft limit. The manual permits it, but recommends another
    /// center of gravity. `None` means that no zone is known.
    pub center_of_gravity_caution_share: Option<f64>,
}

impl PresetConfiguration {
    /// Creates a configuration that has only a polar, as the base of a struct
    /// update.
    pub const fn with_polar(polar: Polar) -> Self {
        Self {
            id: "",
            name: None,
            weglide_id: None,
            polar,
            wing_area: None,
            dmst_index: None,
            olc_handicap: None,
            max_takeoff_mass: None,
            water_tanks: None,
            stall_speed: None,
            min_approach_speed: None,
            vra: None,
            va: None,
            vne: None,
            max_winch_launch_speed: None,
            max_aerotow_speed: None,
            max_landing_gear_speed: None,
            max_airbrake_speed: None,
            flaps: None,
            center_of_gravity_limits: None,
            center_of_gravity_caution_share: None,
        }
    }
}

/// A glide polar, given by three points at a reference mass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Polar {
    /// The total mass of the aircraft at which the points are valid.
    pub reference_mass: Mass,
    /// Three pairs of airspeed and sink rate. Sink rates are positive.
    pub points: [(Speed, Speed); 3],
}

impl Polar {
    /// Creates a polar from three pairs of airspeed and sink rate.
    ///
    /// Sink rates are positive. The three airspeeds must be different.
    pub const fn from_points(points: [(Speed, Speed); 3], reference_mass: Mass) -> Self {
        Self {
            reference_mass,
            points,
        }
    }

    /// Creates a polar from the coefficients of a quadratic equation.
    ///
    /// The coefficients `(a, b, c)` give the positive sink rate
    /// `a·x² + b·x + c` in m/s, where `x` is the airspeed in multiples of
    /// 100 km/h. The points are the unrounded sink rates at 80, 120, and
    /// 170 km/h.
    pub const fn from_coefficients(coefficients: (f64, f64, f64), reference_mass: Mass) -> Self {
        const fn point((a, b, c): (f64, f64, f64), kmh: f64) -> (Speed, Speed) {
            let x = kmh / 100.;
            let sink = (a * x + b) * x + c;
            (
                Speed::from_kilometers_per_hour(kmh),
                Speed::from_meters_per_second(sink),
            )
        }

        Self {
            reference_mass,
            points: [
                point(coefficients, 80.),
                point(coefficients, 120.),
                point(coefficients, 170.),
            ],
        }
    }
}

/// A water tank, or a group of tanks that the pilot fills and dumps together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterTank {
    /// The name of the tank. During a change of configuration, the water
    /// stays in the tank with the same name.
    pub name: &'static str,
    /// The capacity of the tank.
    pub capacity: Volume,
    /// The time to dump a full tank. `None` means that the pilot cannot dump
    /// the tank in flight, or that the time is not known. See
    /// [`Self::can_dump_in_flight()`].
    pub dump_time: Option<Duration>,
    /// The arm of the water.
    pub arm: Option<Length>,
}

impl WaterTank {
    /// Returns whether the pilot can dump the tank in flight.
    ///
    /// Only tanks with a name that starts with "Trim" cannot dump in flight. See
    /// the [conventions](crate#water-tanks).
    pub fn can_dump_in_flight(&self) -> bool {
        !self.name.starts_with("Trim")
    }
}

/// The stall speed and the mass at which it is valid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StallSpeed {
    /// The stall speed.
    pub speed: Speed,
    /// The total mass at which the speed is valid. `None` means that the
    /// source does not give the mass. Use the reference mass of the polar in
    /// this case.
    pub mass: Option<Mass>,
}

/// The never-exceed speed and its decrease with altitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vne {
    /// The never-exceed speed at low altitude.
    pub speed: Speed,
    /// The altitude up to which the speed is constant.
    pub constant_up_to: Option<PressureAltitude>,
    /// The speeds above this altitude, in ascending order of the altitude.
    ///
    /// The table is empty when a constant true airspeed above
    /// [`Self::constant_up_to`] repeats the table of the flight manual. For
    /// this comparison, round the calculated speeds to full units in the
    /// speed unit of the manual. No rounded speed can be higher than the
    /// manual, and none can be more than one unit lower.
    pub table: &'static [(PressureAltitude, Speed)],
}

/// The flap settings of a wing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Flaps {
    /// The wing has no flaps.
    None,
    /// The wing has flaps with these settings.
    Settings {
        /// The total mass of the aircraft at which the
        /// [`FlapSetting::switch_speed`] values are valid. `None` means that
        /// the source does not give the mass. Use the reference mass of the
        /// polar in this case.
        reference_mass: Option<Mass>,
        /// The settings, from the setting for the highest speed to the
        /// setting for the landing.
        settings: &'static [FlapSetting],
    },
}

/// One position of the flap lever and its speeds.
///
/// The two speeds have different purposes. [`Self::switch_speed`] is a
/// recommendation for the best performance and depends on the mass.
/// [`Self::max_speed`] protects the structure and is the same for all masses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlapSetting {
    /// The label of the setting in the cockpit, for example "+1" or "L".
    pub name: &'static str,
    /// The lowest speed at which this setting gives the best performance.
    ///
    /// Below this speed, the next setting in the list is better. This setting
    /// is the best one up to the switch speed of the previous setting in the
    /// list.
    ///
    /// The speed is valid at the reference mass of the flaps. For another
    /// mass, multiply it by the square root of the actual mass divided by the
    /// reference mass.
    ///
    /// `None` means that the source does not give the speed.
    pub switch_speed: Option<Speed>,
    /// The highest permitted speed with this setting.
    ///
    /// Flight manuals call it V<sub>FE</sub>. Do not scale it with the mass.
    pub max_speed: Option<Speed>,
}

/// The limits of the center of gravity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CenterOfGravityLimits {
    /// The same limits are valid for all masses.
    AllMasses(CenterOfGravityRange),
    /// Each total mass has its own limits. The masses are in ascending order.
    ByMass(&'static [(Mass, CenterOfGravityRange)]),
}

/// The permitted range of the center of gravity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CenterOfGravityRange {
    /// The arm of the forward limit.
    pub forward: Length,
    /// The arm of the aft limit.
    pub aft: Length,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::{kg, kmh, liters, mps};
    use approx::assert_relative_eq;

    #[test]
    fn polar_from_coefficients() {
        let polar = Polar::from_coefficients((2.14, -3.87, 2.38), kg(336.));
        assert_eq!(polar.reference_mass, kg(336.));

        let expected = [(80., 0.6536), (120., 0.8176), (170., 1.9856)];
        for ((speed, sink), (expected_speed, expected_sink)) in
            polar.points.into_iter().zip(expected)
        {
            assert_eq!(speed, kmh(expected_speed));
            assert_relative_eq!(sink, mps(expected_sink), max_relative = 1e-14);
        }
    }

    #[test]
    fn only_trim_tanks_cannot_dump_in_flight() {
        for (name, expected) in [
            ("Wing", true),
            ("Tail", true),
            ("Trim", false),
            ("Trim top", false),
        ] {
            let tank = WaterTank {
                name,
                capacity: liters(5.),
                dump_time: None,
                arm: None,
            };
            assert_eq!(tank.can_dump_in_flight(), expected, "{name}");
        }
    }
}
