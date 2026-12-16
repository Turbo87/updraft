use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "IS-28",
    presets: &[Preset {
        id: "is-28b2",
        name: "IS-28B2",
        // Type certificate data sheet EASA.A.453, issue 03, December 2017, page 13
        seats: Some(Seats::Tandem {
            front_arm: None,
            rear_arm: None,
        }),
        typical_empty_mass: Some(kg(400.)),
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(18.24)),
            max_takeoff_mass: Some(kg(590.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.57, -4.24, 2.53),
                kg(620.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
