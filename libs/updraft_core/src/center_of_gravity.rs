use crate::PositiveMass;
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
/// The forward limit is in front of the aft limit. Deserialization fails for other ranges.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CenterOfGravityRange {
    forward_meters: f64,
    aft_meters: f64,
}

impl CenterOfGravityRange {
    /// # Errors
    ///
    /// Returns an error if a limit is not finite, or if the forward limit is not in front
    /// of the aft limit.
    pub fn new(forward_meters: f64, aft_meters: f64) -> Result<Self, InvalidLimits> {
        let finite = forward_meters.is_finite() && aft_meters.is_finite();
        if finite && forward_meters < aft_meters {
            Ok(Self {
                forward_meters,
                aft_meters,
            })
        } else {
            Err(InvalidLimits::Range)
        }
    }
}

impl<'de> Deserialize<'de> for CenterOfGravityRange {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Fields {
            forward_meters: f64,
            aft_meters: f64,
        }

        let fields = Fields::deserialize(deserializer)?;
        Self::new(fields.forward_meters, fields.aft_meters).map_err(serde::de::Error::custom)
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

impl TryFrom<presets::CenterOfGravityRange> for CenterOfGravityRange {
    type Error = InvalidLimits;

    fn try_from(range: presets::CenterOfGravityRange) -> Result<Self, InvalidLimits> {
        Self::new(range.forward.as_meters(), range.aft.as_meters())
    }
}

impl TryFrom<presets::CenterOfGravityLimits> for CenterOfGravityLimits {
    type Error = InvalidLimits;

    fn try_from(limits: presets::CenterOfGravityLimits) -> Result<Self, InvalidLimits> {
        let at_mass = |&(mass, range): &(Mass, presets::CenterOfGravityRange)| {
            let mass = PositiveMass::try_from(mass.as_kilograms());
            Ok(LimitsAtMass {
                mass: mass.map_err(|_| InvalidLimits::Mass)?,
                range: range.try_into()?,
            })
        };
        Ok(match limits {
            presets::CenterOfGravityLimits::AllMasses(range) => Self::AllMasses {
                range: range.try_into()?,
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
    #[error("The mass of a limit must be finite and above zero")]
    Mass,
    #[error("Limits by mass need at least two masses")]
    Count,
    #[error("The masses of the limits must be in ascending order")]
    Order,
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
        json!({ "forwardMeters": forward, "aftMeters": aft })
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
        insta::assert_snapshot!(error(by_mass(&[(325., 0.27, 0.39)])), @"Limits by mass need at least two masses");
        let unordered = by_mass(&[(400., 0.27, 0.39), (400., 0.28, 0.39)]);
        insta::assert_snapshot!(error(unordered), @"The masses of the limits must be in ascending order");
    }

    #[test]
    fn limits_of_each_preset_are_valid() {
        let presets = presets::FAMILIES.iter().flat_map(|family| family.presets);
        for preset in presets {
            for configuration in preset.configurations {
                if let Some(limits) = configuration.center_of_gravity_limits {
                    let id = (preset.id, configuration.id);
                    assert_ok!(CenterOfGravityLimits::try_from(limits), "{id:?}");
                }
            }
        }
    }
}
