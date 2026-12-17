use crate::{MassItem, MassPart, PositiveMass, Water, WaterTanks};
use serde::{Deserialize, Deserializer, Serialize};
use updraft_aircraft_presets as presets;
use updraft_units::{Length, Mass};

/// The limits of the center of gravity in flight.
///
/// All arms are distances behind the reference datum. They are negative in front of it.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum CenterOfGravityLimits {
    /// The same limits are valid for all masses.
    AllMasses { range: CenterOfGravityRange },
    /// Each total mass has its own limits.
    ByMass { limits: LimitsByMass },
}

/// The permitted range of the center of gravity.
///
/// The forward limit is in front of the aft limit, and the caution zone starts between them.
/// Deserialization fails for other ranges.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CenterOfGravityRange {
    forward_meters: f64,
    /// The start of the caution zone, which ends at the aft limit. The flight manual permits
    /// this zone, but recommends another center of gravity. `null` means that there is no
    /// such zone.
    caution_meters: Option<f64>,
    aft_meters: f64,
}

impl CenterOfGravityRange {
    /// # Errors
    ///
    /// Returns an error if a limit is not finite, or if the forward limit is not in front
    /// of the aft limit. It also returns an error if the caution zone does not start between
    /// the limits.
    pub fn new(
        forward_meters: f64,
        caution_meters: Option<f64>,
        aft_meters: f64,
    ) -> Result<Self, InvalidLimits> {
        let finite = forward_meters.is_finite() && aft_meters.is_finite();
        if !finite || forward_meters >= aft_meters {
            return Err(InvalidLimits::Range);
        }
        let limits = forward_meters..=aft_meters;
        if caution_meters.is_some_and(|caution| !limits.contains(&caution)) {
            return Err(InvalidLimits::Caution);
        }
        Ok(Self {
            forward_meters,
            caution_meters,
            aft_meters,
        })
    }

    /// Returns whether an arm within the limits is in the caution zone.
    fn needs_caution(&self, arm_meters: f64) -> bool {
        let caution = self.caution_meters.unwrap_or(self.aft_meters);
        caution < self.aft_meters && arm_meters >= caution
    }
}

impl<'de> Deserialize<'de> for CenterOfGravityRange {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Fields {
            forward_meters: f64,
            caution_meters: Option<f64>,
            aft_meters: f64,
        }

        let fields = Fields::deserialize(deserializer)?;
        Self::new(
            fields.forward_meters,
            fields.caution_meters,
            fields.aft_meters,
        )
        .map_err(serde::de::Error::custom)
    }
}

impl CenterOfGravityLimits {
    /// Returns the limits at a total mass.
    ///
    /// The limits and the caution zone between two masses are interpolated. Below the lowest mass and above the
    /// highest mass, the limits of this mass are valid.
    fn at(&self, kilograms: f64) -> CenterOfGravityRange {
        let limits = match self {
            Self::AllMasses { range } => return *range,
            Self::ByMass { limits } => &limits.0,
        };
        let index = limits.partition_point(|limit| limit.mass.0 <= kilograms);
        let (Some(lower), Some(higher)) = (index.checked_sub(1), limits.get(index)) else {
            return limits[index.min(limits.len() - 1)].range;
        };
        let lower = limits[lower];
        let share = (kilograms - lower.mass.0) / (higher.mass.0 - lower.mass.0);
        let between = |lower: f64, higher: f64| lower + share * (higher - lower);
        let (lower, higher) = (lower.range, higher.range);
        // Limits without a caution zone have an empty zone at the aft limit.
        let has_caution_zone = lower.caution_meters.or(higher.caution_meters).is_some();
        let caution =
            |range: CenterOfGravityRange| range.caution_meters.unwrap_or(range.aft_meters);
        CenterOfGravityRange {
            forward_meters: between(lower.forward_meters, higher.forward_meters),
            caution_meters: has_caution_zone.then(|| between(caution(lower), caution(higher))),
            aft_meters: between(lower.aft_meters, higher.aft_meters),
        }
    }

    /// Returns the highest mass of limits by mass. Limits for all masses have none.
    fn max_mass(&self) -> Option<PositiveMass> {
        match self {
            Self::AllMasses { .. } => None,
            Self::ByMass { limits } => limits.0.last().map(|limit| limit.mass),
        }
    }
}

/// The limits for at least two masses, in ascending order of the mass.
///
/// Deserialization fails for other lists.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct LimitsByMass(Vec<LimitsAtMass>);

/// The limits of the center of gravity at one total mass.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LimitsAtMass {
    pub mass: PositiveMass,
    pub range: CenterOfGravityRange,
}

impl TryFrom<Vec<LimitsAtMass>> for LimitsByMass {
    type Error = InvalidLimits;

    fn try_from(limits: Vec<LimitsAtMass>) -> Result<Self, InvalidLimits> {
        if limits.len() < 2 {
            return Err(InvalidLimits::Count);
        }
        if !limits.is_sorted_by(|lower, higher| lower.mass < higher.mass) {
            return Err(InvalidLimits::Order);
        }
        Ok(Self(limits))
    }
}

impl<'de> Deserialize<'de> for LimitsByMass {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl CenterOfGravityLimits {
    /// Converts the limits of a preset. `caution_share` is the share of the range between the
    /// limits that is a caution zone.
    ///
    /// # Errors
    ///
    /// Returns an error if the limits are not valid.
    pub fn from_preset(
        limits: presets::CenterOfGravityLimits,
        caution_share: Option<f64>,
    ) -> Result<Self, InvalidLimits> {
        let convert = |range: presets::CenterOfGravityRange| {
            let (forward, aft) = (range.forward.as_meters(), range.aft.as_meters());
            let caution = caution_share.map(|share| aft - share * (aft - forward));
            CenterOfGravityRange::new(forward, caution, aft)
        };
        let at_mass = |&(mass, range): &(Mass, presets::CenterOfGravityRange)| {
            let mass = PositiveMass::try_from(mass.as_kilograms());
            Ok(LimitsAtMass {
                mass: mass.map_err(|_| InvalidLimits::Mass)?,
                range: convert(range)?,
            })
        };
        Ok(match limits {
            presets::CenterOfGravityLimits::AllMasses(range) => Self::AllMasses {
                range: convert(range)?,
            },
            presets::CenterOfGravityLimits::ByMass(limits) => {
                let limits = limits.iter().map(at_mass);
                let limits = limits.collect::<Result<Vec<_>, _>>()?;
                Self::ByMass {
                    limits: limits.try_into()?,
                }
            }
        })
    }
}

/// The reason why [`CenterOfGravityLimits`] are not valid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum InvalidLimits {
    #[error("The forward limit must be in front of the aft limit")]
    Range,
    #[error("The caution zone must start between the limits")]
    Caution,
    #[error("The mass of a limit must be finite and above zero")]
    Mass,
    #[error("Limits by mass need at least two masses")]
    Count,
    #[error("The masses of the limits must be in ascending order")]
    Order,
}

/// The center of gravity of the active aircraft with everything on board.
///
/// It is for information only. The flight manual has priority.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum CenterOfGravity {
    /// Updraft cannot calculate it, because values are missing.
    Missing {
        /// The parts on board without an arm.
        arms: Vec<MassPart>,
        /// Whether the active configuration has no limits.
        limits: bool,
    },
    Known {
        current: CenterOfGravityPoint,
        limits: CenterOfGravityLimits,
        /// `null` without water that the pilot can dump in flight.
        dump: Option<CenterOfGravityDump>,
    },
}

/// The center of gravity at one total mass.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CenterOfGravityPoint {
    pub kilograms: f64,
    /// The distance behind the reference datum. It is negative in front of the datum.
    pub arm_meters: f64,
    /// The limits at this mass.
    pub range: CenterOfGravityRange,
    pub status: CenterOfGravityStatus,
}

/// How a center of gravity relates to the limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum CenterOfGravityStatus {
    /// Within the limits, and not in the caution zone.
    Within,
    /// Within the limits, but in the caution zone.
    Caution,
    TooFarForward,
    TooFarAft,
    /// The arm is within the limits, but the mass is higher than the highest mass of the
    /// limits. Limits for all masses end at the maximum takeoff mass.
    MassTooHigh,
}

impl CenterOfGravityStatus {
    /// Returns a higher number for a worse status. All violated limits are equally bad.
    fn severity(self) -> u8 {
        match self {
            Self::Within => 0,
            Self::Caution => 1,
            Self::TooFarForward | Self::TooFarAft | Self::MassTooHigh => 2,
        }
    }
}

/// The center of gravity while the pilot dumps all water that can dump in flight.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CenterOfGravityDump {
    /// The points from the current one to the end. The list is empty if the dump time of a
    /// tank with water is not known.
    pub path: Vec<CenterOfGravityPoint>,
    /// The point after the dump. Only water that cannot dump in flight stays on board.
    pub end: CenterOfGravityPoint,
    /// The worst status on the path. It is `null` if it is not worse than the status of the
    /// current point and the status at the end.
    pub path_status: Option<CenterOfGravityStatus>,
}

/// The sum of the masses of some parts and of their moments about the reference datum.
#[derive(Clone, Copy, Debug, Default)]
struct Moment {
    kilograms: f64,
    kilogram_meters: f64,
}

impl Moment {
    fn add(&mut self, kilograms: f64, arm_meters: f64) {
        self.kilograms += kilograms;
        self.kilogram_meters += kilograms * arm_meters;
    }
}

impl CenterOfGravity {
    /// Calculates the center of gravity of everything on board.
    ///
    /// `items` has one item for each part, also for the water in each tank.
    pub(crate) fn new(
        items: &[MassItem],
        limits: Option<CenterOfGravityLimits>,
        max_takeoff_mass: Option<PositiveMass>,
        water: &Water,
        tanks: &WaterTanks,
    ) -> Self {
        let missing = items.iter().filter(|item| item.arm_meters.is_none());
        let arms: Vec<_> = missing.map(|item| item.part.clone()).collect();
        let limits = match limits {
            Some(limits) if arms.is_empty() => limits,
            limits => {
                let limits = limits.is_none();
                return Self::Missing { arms, limits };
            }
        };

        let mut without_water = Moment::default();
        for item in items {
            if !matches!(item.part, MassPart::Water { .. }) {
                without_water.add(item.kilograms, item.arm_meters.unwrap_or_default());
            }
        }
        let max_mass = limits.max_mass().or(max_takeoff_mass);
        let point = |water: &Water| {
            let mut moment = without_water;
            for tank in tanks.iter() {
                let arm = tank.arm_meters.unwrap_or_default();
                moment.add(water.in_tank(tank), arm);
            }
            let kilograms = moment.kilograms;
            let arm_meters = moment.kilogram_meters / kilograms;
            let range = limits.at(kilograms);
            let status = if arm_meters < range.forward_meters {
                CenterOfGravityStatus::TooFarForward
            } else if arm_meters > range.aft_meters {
                CenterOfGravityStatus::TooFarAft
            } else if max_mass.is_some_and(|max_mass| kilograms > max_mass.0) {
                CenterOfGravityStatus::MassTooHigh
            } else if range.needs_caution(arm_meters) {
                CenterOfGravityStatus::Caution
            } else {
                CenterOfGravityStatus::Within
            };
            CenterOfGravityPoint {
                kilograms,
                arm_meters,
                range,
                status,
            }
        };

        let current = point(water);
        let dumped = water.after_complete_dump(tanks);
        let dump = (dumped != *water).then(|| {
            let end = point(&dumped);
            let path: Vec<_> = water.dump_steps(tanks).iter().map(point).collect();
            let at_ends = current.status.severity().max(end.status.severity());
            let statuses = path.iter().map(|point| point.status);
            let worst = statuses.max_by_key(|status| status.severity());
            CenterOfGravityDump {
                path_status: worst.filter(|status| status.severity() > at_ends),
                path,
                end,
            }
        });
        Self::Known {
            current,
            limits,
            dump,
        }
    }
}

/// A seat of an aircraft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum Seat {
    /// The only seat, the front seat, or one of two seats side by side.
    Front,
    /// The rear seat of an aircraft with tandem seats.
    Rear,
}

/// The distance of the persons in the seats behind the reference datum. It is negative in
/// front of the datum.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase", default)]
pub struct SeatArms {
    /// The arm of the only seat, the front seat, or both seats side by side.
    pub front_meters: Option<f64>,
    /// The arm of the rear seat. It has a meaning only with tandem seats.
    pub rear_meters: Option<f64>,
}

impl SeatArms {
    /// Returns these arms with the missing arms from `preset`.
    pub fn or(self, preset: Self) -> Self {
        Self {
            front_meters: self.front_meters.or(preset.front_meters),
            rear_meters: self.rear_meters.or(preset.rear_meters),
        }
    }

    pub fn of(&self, seat: Seat) -> Option<f64> {
        match seat {
            Seat::Front => self.front_meters,
            Seat::Rear => self.rear_meters,
        }
    }

    pub fn set(&mut self, seat: Seat, arm_meters: Option<f64>) {
        match seat {
            Seat::Front => self.front_meters = arm_meters,
            Seat::Rear => self.rear_meters = arm_meters,
        }
    }
}

impl From<presets::Seats> for SeatArms {
    fn from(seats: presets::Seats) -> Self {
        let (front, rear) = match seats {
            presets::Seats::One { arm } | presets::Seats::SideBySide { arm } => (arm, None),
            presets::Seats::Tandem {
                front_arm,
                rear_arm,
            } => (front_arm, rear_arm),
        };
        Self {
            front_meters: front.map(Length::as_meters),
            rear_meters: rear.map(Length::as_meters),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};
    use serde_json::{Value, json};

    fn range(forward: f64, aft: f64) -> Value {
        json!({ "forwardMeters": forward, "cautionMeters": null, "aftMeters": aft })
    }

    /// Returns the range from 0.2 to 0.4 m with a caution zone.
    fn with_caution(caution: f64) -> Value {
        json!({ "forwardMeters": 0.2, "cautionMeters": caution, "aftMeters": 0.4 })
    }

    fn by_mass(limits: &[(f64, f64, f64)]) -> Value {
        let limits = limits.iter();
        let limits = limits
            .map(|&(mass, forward, aft)| json!({ "mass": mass, "range": range(forward, aft) }));
        json!({ "type": "byMass", "limits": limits.collect::<Vec<_>>() })
    }

    #[test]
    fn limits_serialize_to_json_and_back() {
        for json in [
            json!({ "type": "allMasses", "range": range(-0.05, 0.4) }),
            by_mass(&[(325., 0.27, 0.39), (525., 0.305, 0.39)]),
            json!({ "type": "allMasses", "range": with_caution(0.4) }),
        ] {
            let limits: CenterOfGravityLimits = assert_ok!(serde_json::from_value(json.clone()));
            assert_eq!(assert_ok!(serde_json::to_value(limits)), json);
        }
    }

    #[test]
    fn invalid_limits_are_rejected() {
        let error = |json: Value| {
            assert_err!(serde_json::from_value::<CenterOfGravityLimits>(json)).to_string()
        };
        let reversed = json!({ "type": "allMasses", "range": range(0.4, 0.4) });
        insta::assert_snapshot!(error(reversed), @"The forward limit must be in front of the aft limit");
        for caution in [0.19, 0.41] {
            let outside = json!({ "type": "allMasses", "range": with_caution(caution) });
            insta::allow_duplicates! {
                insta::assert_snapshot!(error(outside), @"The caution zone must start between the limits");
            }
        }
        insta::assert_snapshot!(error(by_mass(&[(325., 0.27, 0.39)])), @"Limits by mass need at least two masses");
        let unordered = by_mass(&[(400., 0.27, 0.39), (400., 0.28, 0.39)]);
        insta::assert_snapshot!(error(unordered), @"The masses of the limits must be in ascending order");
    }

    #[test]
    fn limits_of_each_preset_are_valid() {
        let presets = presets::FAMILIES.iter().flat_map(|family| family.presets);
        for preset in presets {
            for configuration in preset.configurations {
                let caution_share = configuration.center_of_gravity_caution_share;
                if let Some(limits) = configuration.center_of_gravity_limits {
                    let id = (preset.id, configuration.id);
                    assert_ok!(
                        CenterOfGravityLimits::from_preset(limits, caution_share),
                        "{id:?}"
                    );
                }
            }
        }
    }
}
