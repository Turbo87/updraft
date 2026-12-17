use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "Cirrus",
    presets: &[
        Preset {
            id: "cirrus",
            name: "Cirrus",
            // German type certificate data sheet 265, issue 3, October 1979, pages 1
            // and 2
            seats: Some(Seats::One { arm: None }),
            typical_empty_mass: Some(kg(276.)),
            configurations: &[PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                wing_area: Some(m2(12.6)),
                max_takeoff_mass: Some(kg(400.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (2.3, -3.46, 1.9),
                    kg(378.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "cirrus-l265",
            name: "Cirrus L265",
            // German type certificate data sheet 265, issue 3, October 1979, pages 1
            // and 2
            seats: Some(Seats::One { arm: None }),
            typical_empty_mass: Some(kg(276.)),
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(12.6)),
                max_takeoff_mass: Some(kg(400.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.29, -1.36, 0.77),
                    kg(378.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
