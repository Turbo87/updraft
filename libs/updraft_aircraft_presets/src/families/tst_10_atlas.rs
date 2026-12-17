use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "TST-10 Atlas",
    presets: &[Preset {
        id: "tst-10-atlas",
        name: "TST-10 Atlas",
        // Aircraft Manual TST-10 M, May 2005, English edition, page 7
        seats: Some(Seats::One { arm: None }),
        typical_empty_mass: Some(kg(201.)),
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(9.85)),
            max_takeoff_mass: Some(kg(320.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.48, -3.73, 2.07),
                kg(300.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
