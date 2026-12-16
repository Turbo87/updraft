use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "Reiher",
    presets: &[Preset {
        id: "reiher",
        name: "Reiher",
        // No flight manual, type certificate, or manufacturer document with the number
        // of seats was available. The value comes from the Wikipedia article "DFS
        // Reiher", as of December 2026.
        seats: Some(Seats::One { arm: None }),
        typical_empty_mass: Some(kg(336.)),
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(19.)),
            max_takeoff_mass: Some(kg(450.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (3.37, -3.51, 1.42),
                kg(420.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
