use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "ASK 14",
    presets: &[Preset {
        id: "ask-14",
        name: "ASK 14",
        // German type certificate data sheet 684, issue 5, February 1991, page 3
        seats: Some(Seats::One { arm: None }),
        typical_empty_mass: Some(kg(245.)),
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(12.68)),
            max_takeoff_mass: Some(kg(360.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.86, -3.8, 2.03),
                kg(330.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
