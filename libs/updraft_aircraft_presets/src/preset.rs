use crate::PresetConfiguration;
use updraft_units::{Length, Mass, Volume};

/// A group of aircraft variants that pilots know under one name.
///
/// The crate documentation defines what belongs to one family.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Family {
    /// The name in the preset list, for example "Discus 2".
    pub name: &'static str,
    /// The variants of this family.
    pub presets: &'static [Preset],
}

/// The known values of one airframe variant.
///
/// All arms are distances from the reference datum of the flight manual.
/// Positive arms are behind the datum.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preset {
    /// The permanent ID. It is unique across all families.
    pub id: &'static str,
    /// The name of the variant, for example "Discus 2c FES".
    pub name: &'static str,
    /// Other spellings of the name, for the comparison with the free-text
    /// types in FlarmNet.
    pub alternative_names: &'static [&'static str],
    /// A typical empty mass, without removable equipment and trim ballast.
    ///
    /// The empty mass of a real aircraft is different. It comes from the weighing report.
    /// With several spans, this is the value for the heaviest one.
    pub typical_empty_mass: Option<Mass>,
    /// The seats and their arms.
    pub seats: Option<Seats>,
    /// The arm of the baggage.
    pub baggage_arm: Option<Length>,
    /// Removable equipment of the electric propulsion, for example FES batteries.
    /// The aircraft can fly without it, but it is usually on board.
    pub propulsion_equipment: &'static [Equipment],
    /// All other equipment that the pilot can remove, for example a fin battery.
    pub removable_equipment: &'static [Equipment],
    /// The ballast that the pilot can add to correct the center of gravity.
    pub trim_ballast: Option<TrimBallast>,
    /// The engine type.
    pub engine: Option<Engine>,
    /// The fuel of a petrol or jet engine.
    pub fuel: Option<Fuel>,
    /// The states of the wing. Each preset has at least one configuration.
    pub configurations: &'static [PresetConfiguration],
}

impl Preset {
    /// A preset without any values, as the base of a struct update.
    pub const EMPTY: Self = Self {
        id: "",
        name: "",
        alternative_names: &[],
        typical_empty_mass: None,
        seats: None,
        baggage_arm: None,
        propulsion_equipment: &[],
        removable_equipment: &[],
        trim_ballast: None,
        engine: None,
        fuel: None,
        configurations: &[],
    };
}

/// The seats of an aircraft.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seats {
    /// A single-seat aircraft.
    One {
        /// The arm of the pilot.
        arm: Option<Length>,
    },
    /// A two-seat aircraft with one seat behind the other.
    Tandem {
        /// The arm of the person in the front seat.
        front_arm: Option<Length>,
        /// The arm of the person in the rear seat.
        rear_arm: Option<Length>,
    },
    /// A two-seat aircraft with the seats beside each other.
    SideBySide {
        /// The arm of each person.
        arm: Option<Length>,
    },
}

/// An item of equipment that the empty mass does not include.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Equipment {
    /// The name of the item.
    pub name: &'static str,
    /// The mass of the item.
    pub mass: Mass,
    /// The arm of the item.
    pub arm: Option<Length>,
}

/// Removable ballast that the empty mass does not include.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrimBallast {
    /// The name of the ballast.
    pub name: &'static str,
    /// The mass of all pieces together.
    pub max_mass: Mass,
    /// The mass of one piece.
    pub piece_mass: Option<Mass>,
    /// The arm of the ballast.
    pub arm: Option<Length>,
}

/// The use and the drive of an engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    /// The aircraft has no engine.
    None,
    /// The engine can extend a flight, but it cannot launch the aircraft.
    Sustainer(Drive),
    /// The engine can launch the aircraft.
    SelfLaunch(Drive),
}

/// The drive of an engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drive {
    /// A piston engine.
    Petrol,
    /// An electric motor, for example an FES.
    Electric,
    /// A jet turbine.
    Jet,
}

/// The fuel of an engine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fuel {
    /// The usable capacity of all fuel tanks together.
    pub capacity: Option<Volume>,
    /// The volume that the engine uses in one hour.
    pub consumption_per_hour: Option<Volume>,
    /// The arm of the fuel.
    pub arm: Option<Length>,
}
