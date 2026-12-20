use crate::PositiveMass;
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

/// The mass of each person before the pilot enters it.
const DEFAULT_MASS: PositiveMass = PositiveMass(85.);

/// The permanent ID of a [`Pilot`]. The shell creates it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct PilotId(pub Uuid);

/// All pilots and the selection of the active one.
///
/// The active pilot always exists. Deserialization replaces a selection that breaks this rule
/// with the first pilot, and fails without pilots.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Pilots {
    active_pilot_id: PilotId,
    pilots: Vec<Pilot>,
}

/// The values of one pilot. They do not depend on the aircraft.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Pilot {
    pub id: PilotId,
    /// The name, or `null` if the pilot did not enter it.
    pub name: Option<String>,
    /// The mass of the pilot with the parachute.
    #[serde(default = "default_mass")]
    pub mass: PositiveMass,
    /// The usual mass of the second person in an aircraft with two seats.
    #[serde(default = "default_mass")]
    pub second_person_mass: PositiveMass,
}

fn default_mass() -> PositiveMass {
    DEFAULT_MASS
}

/// A new value for a [`Pilot`].
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PilotChange {
    Name { name: Option<String> },
    Mass { mass: PositiveMass },
    SecondPersonMass { second_person_mass: PositiveMass },
}

impl Pilots {
    /// Creates the pilots of a new installation: one pilot without a name.
    pub fn new_installation(id: PilotId) -> Self {
        Self {
            active_pilot_id: id,
            pilots: vec![Pilot {
                id,
                name: None,
                mass: DEFAULT_MASS,
                second_person_mass: DEFAULT_MASS,
            }],
        }
    }

    /// Returns the active pilot.
    pub fn active(&self) -> &Pilot {
        let mut pilots = self.pilots.iter();
        pilots
            .find(|pilot| pilot.id == self.active_pilot_id)
            .expect("the active pilot exists")
    }

    /// Changes one value of a pilot.
    ///
    /// # Errors
    ///
    /// Returns an error if the pilot does not exist.
    pub fn change(&mut self, id: PilotId, change: PilotChange) -> Result<(), UnknownPilot> {
        let mut pilots = self.pilots.iter_mut();
        let pilot = pilots.find(|pilot| pilot.id == id).ok_or(UnknownPilot)?;
        match change {
            PilotChange::Name { name } => pilot.name = name,
            PilotChange::Mass { mass } => pilot.mass = mass,
            PilotChange::SecondPersonMass { second_person_mass } => {
                pilot.second_person_mass = second_person_mass;
            }
        }
        Ok(())
    }
}

impl<'de> Deserialize<'de> for Pilots {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Fields {
            active_pilot_id: Option<PilotId>,
            pilots: Vec<Pilot>,
        }

        let Fields {
            active_pilot_id,
            pilots,
        } = Fields::deserialize(deserializer)?;
        let first = pilots.first().map(|pilot| pilot.id);
        let first = first.ok_or_else(|| serde::de::Error::custom("there is no pilot"))?;
        let active = active_pilot_id.filter(|id| pilots.iter().any(|pilot| pilot.id == *id));
        if active.is_none() {
            tracing::warn!("Active pilot is missing, the first one is active");
        }
        Ok(Self {
            active_pilot_id: active.unwrap_or(first),
            pilots,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The pilot does not exist")]
pub struct UnknownPilot;
