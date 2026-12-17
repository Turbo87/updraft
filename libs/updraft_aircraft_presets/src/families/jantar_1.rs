use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "Jantar 1",
    presets: &[Preset {
        id: "jantar-1",
        name: "Jantar 1",
        // German type certificate data sheet 387, issue 1, February 1991, page 3, for
        // the SZD-38A
        seats: Some(Seats::One { arm: None }),
        typical_empty_mass: Some(kg(295.)),
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(13.38)),
            max_takeoff_mass: Some(kg(515.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (3.01, -5.57, 3.23),
                kg(401.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
