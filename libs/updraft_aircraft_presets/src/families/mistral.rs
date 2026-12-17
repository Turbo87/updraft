use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "Mistral",
    presets: &[Preset {
        id: "mistral",
        name: "Mistral",
        // German type certificate data sheet 329, issue 5, July 1998, page 3, for the
        // Mistral-C
        seats: Some(Seats::One { arm: None }),
        typical_empty_mass: Some(kg(235.)),
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(10.9)),
            max_takeoff_mass: Some(kg(350.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.14, -2.98, 2.03),
                kg(327.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
