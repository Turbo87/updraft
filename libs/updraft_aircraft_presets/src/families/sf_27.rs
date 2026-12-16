use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "SF 27",
    presets: &[
        Preset {
            id: "sf-27",
            name: "SF 27",
            // Type certificate data sheet EASA.A.104, issue 03, September 2012, pages 4
            // and 5
            seats: Some(Seats::One { arm: None }),
            typical_empty_mass: Some(kg(210.)),
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(13.)),
                max_takeoff_mass: Some(kg(320.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (3.64, -5.72, 2.89),
                    kg(390.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "sf-27m",
            name: "SF 27M",
            // German type certificate data sheet 678, issue 3, June 1978, pages 1 and
            // 2, for the SF 27 M-A
            seats: Some(Seats::One { arm: None }),
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(12.)),
                max_takeoff_mass: Some(kg(320.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.59, -2.28, 1.51),
                    kg(360.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
