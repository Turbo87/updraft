use crate::{
    AircraftProfiles, CenterOfGravity, Engine, Equipment, Pilot, PositiveMass, Seat, SeatLayout,
    TrimBallast, Water,
};
use serde::{Deserialize, Deserializer, Serialize};
use updraft_units::Mass;

/// The second person, the baggage, and the fuel on board, which the pilot sets for one flight.
///
/// The pilot is always on board. [`Pilot::mass`] has the mass of the pilot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Load {
    /// `None` if the pilot flies alone.
    pub second_person: Option<SecondPerson>,
    pub baggage: BaggageMass,
    pub fuel_liters: FuelAmount,
}

/// The second person in an aircraft with two seats.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SecondPerson {
    /// The mass with the parachute.
    pub mass: PositiveMass,
    /// Whether this person has the front seat and the pilot the rear seat. It is
    /// always `false` without tandem seats.
    pub in_front: bool,
}

/// A change of the [`Load`].
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum LoadChange {
    /// Moves the pilot to the front or the rear seat. With the pilot in the rear seat,
    /// a second person is always on board.
    PilotSeat {
        rear: bool,
    },
    /// A new second person has the usual mass from [`Pilot::second_person_mass`].
    /// Without a second person, the pilot has the front seat.
    SecondPersonOnBoard {
        on_board: bool,
    },
    /// Changes nothing without a second person on board.
    SecondPersonMass {
        mass: PositiveMass,
    },
    Baggage {
        baggage: BaggageMass,
    },
    /// Changes the fuel, up to the fuel capacity of the aircraft.
    Fuel {
        liters: FuelAmount,
    },
}

impl Load {
    /// Returns the load after a change.
    pub fn with(mut self, change: LoadChange, pilot: &Pilot) -> Self {
        let second_person = self.second_person.unwrap_or(SecondPerson {
            mass: pilot.second_person_mass,
            in_front: false,
        });
        match change {
            LoadChange::PilotSeat { rear: true } => {
                self.second_person = Some(SecondPerson {
                    in_front: true,
                    ..second_person
                });
            }
            LoadChange::PilotSeat { rear: false } => {
                if let Some(second_person) = &mut self.second_person {
                    second_person.in_front = false;
                }
            }
            LoadChange::SecondPersonOnBoard { on_board } => {
                self.second_person = on_board.then_some(second_person);
            }
            LoadChange::SecondPersonMass { mass } => {
                if let Some(second_person) = &mut self.second_person {
                    second_person.mass = mass;
                }
            }
            LoadChange::Baggage { baggage } => self.baggage = baggage,
            LoadChange::Fuel { liters } => self.fuel_liters = liters,
        }
        self
    }

    /// Returns the load that fits the active aircraft.
    ///
    /// With one seat, nobody else is on board. Without a known fuel capacity, the aircraft
    /// has no fuel.
    pub fn reduced_to_fit(mut self, aircraft: &AircraftProfiles) -> Self {
        let capacity = aircraft.active_fuel_capacity();
        let capacity = capacity.map_or(0., |capacity| capacity.0);
        self.fuel_liters = FuelAmount(self.fuel_liters.0.min(capacity));
        match aircraft.active_seats() {
            SeatLayout::One => self.second_person = None,
            SeatLayout::Tandem => {}
            SeatLayout::SideBySide => {
                if let Some(second_person) = &mut self.second_person {
                    second_person.in_front = false;
                }
            }
        }
        self
    }

    /// Returns the load with the takeoff mass.
    pub fn published(&self, takeoff_mass: Option<TakeoffMass>) -> PublishedLoad {
        PublishedLoad {
            second_person: self.second_person,
            baggage: self.baggage,
            fuel_liters: self.fuel_liters,
            takeoff_mass,
        }
    }
}

/// The [`Load`] as the core publishes it, with the takeoff mass.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PublishedLoad {
    /// `null` if the pilot flies alone.
    pub second_person: Option<SecondPerson>,
    pub baggage: BaggageMass,
    /// It is zero while the fuel capacity of the active aircraft is not known.
    pub fuel_liters: FuelAmount,
    /// `null` if neither the pilot nor the preset supplies the empty mass.
    pub takeoff_mass: Option<TakeoffMass>,
}

/// The mass of the active aircraft with everything on board.
///
/// It follows the water in flight.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TakeoffMass {
    /// The empty aircraft, the pilot, and all other parts that are not empty.
    pub items: Vec<MassItem>,
    /// Whether the empty mass is the typical mass from the preset. The takeoff mass is then
    /// an estimate.
    pub empty_mass_from_preset: bool,
    pub total_kilograms: f64,
    /// The maximum takeoff mass, or `null` if the active configuration has none.
    pub max: Option<PositiveMass>,
    pub center_of_gravity: CenterOfGravity,
}

/// One part of the [`TakeoffMass`].
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct MassItem {
    pub part: MassPart,
    pub kilograms: f64,
    /// The distance behind the reference datum, or `None` if it is not known. Clients do
    /// not need it, because [`CenterOfGravity`] names the missing arms.
    #[serde(skip)]
    pub arm_meters: Option<f64>,
}

/// The part that a [`MassItem`] belongs to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum MassPart {
    EmptyAircraft,
    /// The item of removable equipment with this name.
    Equipment {
        name: String,
    },
    /// The trim ballast with this name.
    TrimBallast {
        name: String,
    },
    Pilot,
    SecondPerson,
    Baggage,
    Fuel,
    /// The water in the tank with this name.
    Water {
        tank: String,
    },
}

impl TakeoffMass {
    /// Adds up the masses of the active configuration.
    ///
    /// One liter of water has a mass of 1 kg. The mass of the fuel follows from
    /// [`Engine::fuel_density()`].
    ///
    /// Returns `None` if the configuration has no empty mass.
    pub fn new(
        aircraft: &AircraftProfiles,
        pilot: &Pilot,
        load: &Load,
        water: &Water,
    ) -> Option<Self> {
        let item = |part, kilograms, arm_meters| MassItem {
            part,
            kilograms,
            arm_meters,
        };
        let empty_mass = aircraft.active_empty_mass()?;
        let mut items = vec![item(
            MassPart::EmptyAircraft,
            empty_mass.mass.0,
            aircraft.active_empty_arm_meters(),
        )];

        let equipment = aircraft.active_equipment().into_iter();
        let equipment = equipment.filter(|equipment| equipment.on_board);
        items.extend(equipment.map(|equipment| {
            let Equipment {
                name,
                mass,
                arm_meters,
            } = equipment.item;
            item(MassPart::Equipment { name }, mass.0, arm_meters)
        }));
        items.extend(aircraft.active_trim_ballast().into_iter().map(|ballast| {
            let kilograms = ballast.kilograms();
            let TrimBallast {
                name, arm_meters, ..
            } = ballast.ballast;
            item(MassPart::TrimBallast { name }, kilograms, arm_meters)
        }));

        let arms = aircraft.active_seat_arms();
        let (pilot_seat, second_seat) = match (aircraft.active_seats(), load.second_person) {
            (SeatLayout::Tandem, Some(person)) if person.in_front => (Seat::Rear, Seat::Front),
            (SeatLayout::Tandem, _) => (Seat::Front, Seat::Rear),
            (SeatLayout::One | SeatLayout::SideBySide, _) => (Seat::Front, Seat::Front),
        };
        items.push(item(MassPart::Pilot, pilot.mass.0, arms.of(pilot_seat)));
        items.extend(
            load.second_person
                .map(|person| item(MassPart::SecondPerson, person.mass.0, arms.of(second_seat))),
        );

        let baggage_arm = aircraft.active_baggage_arm_meters();
        items.push(item(MassPart::Baggage, load.baggage.0, baggage_arm));
        let fuel_density = aircraft.active_engine().and_then(Engine::fuel_density);
        items.extend(fuel_density.map(|density| {
            let kilograms = load.fuel_liters.0 * density;
            item(MassPart::Fuel, kilograms, aircraft.active_fuel_arm_meters())
        }));

        let tanks = aircraft.active_water_tanks();
        items.extend(tanks.iter().map(|tank| {
            let part = MassPart::Water {
                tank: tank.name.clone(),
            };
            item(part, water.in_tank(tank), tank.arm_meters)
        }));
        items.retain(|item| item.kilograms > 0.);

        let max = aircraft.active_max_takeoff_mass();
        let limits = aircraft.active_center_of_gravity_limits();
        Some(Self {
            total_kilograms: items.iter().map(|item| item.kilograms).sum(),
            center_of_gravity: CenterOfGravity::new(&items, limits, max, water, &tanks),
            items,
            empty_mass_from_preset: empty_mass.from_preset,
            max,
        })
    }

    /// Returns the mass of all parts together.
    pub fn total(&self) -> Mass {
        Mass::from_kilograms(self.total_kilograms)
    }
}

/// A finite, nonnegative mass of the baggage in kilograms. Deserialization fails for
/// other numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct BaggageMass(f64);

impl<'de> Deserialize<'de> for BaggageMass {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        f64::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl TryFrom<f64> for BaggageMass {
    type Error = InvalidBaggageMass;

    fn try_from(kilograms: f64) -> Result<Self, InvalidBaggageMass> {
        if kilograms.is_finite() && kilograms >= 0. {
            Ok(Self(kilograms))
        } else {
            Err(InvalidBaggageMass)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The mass of the baggage must be finite and nonnegative")]
pub struct InvalidBaggageMass;

/// A finite, nonnegative amount of fuel in liters. Deserialization fails for other
/// numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct FuelAmount(f64);

impl<'de> Deserialize<'de> for FuelAmount {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        f64::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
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
