use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "Cobra",
    presets: &[Preset {
        id: "cobra",
        name: "Cobra",
        // German type certificate data sheet 292, issue 6, January 1996, page 3, for
        // the SZD-36A
        seats: Some(Seats::One { arm: None }),
        typical_empty_mass: Some(kg(275.)),
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(11.6)),
            max_takeoff_mass: Some(kg(405.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.08, -3.41, 2.07),
                kg(348.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
