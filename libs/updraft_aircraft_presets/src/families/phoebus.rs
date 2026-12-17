use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "Phoebus",
    presets: &[
        Preset {
            id: "phoebus-a",
            name: "Phoebus A",
            // Type certificate data sheet EASA.A.635, issue 01, September 2016, pages
            // 14 and 17, for the Phoebus A1 and A0
            seats: Some(Seats::One { arm: None }),
            typical_empty_mass: Some(kg(220.)),
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(13.16)),
                max_takeoff_mass: Some(kg(350.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.28, -1.43, 1.35),
                    kg(395.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "phoebus-b",
            name: "Phoebus B",
            // Type certificate data sheet EASA.A.635, issue 01, September 2016, page
            // 20, for the Phoebus B1
            seats: Some(Seats::One { arm: None }),
            typical_empty_mass: Some(kg(225.)),
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(13.1)),
                max_takeoff_mass: Some(kg(350.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.34, -2.16, 1.39),
                    kg(327.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "phoebus-c",
            name: "Phoebus C",
            // Type certificate data sheet EASA.A.635, issue 01, September 2016, page 24
            seats: Some(Seats::One { arm: None }),
            typical_empty_mass: Some(kg(225.)),
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(14.06)),
                max_takeoff_mass: Some(kg(350.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.28, -1.43, 0.85),
                    kg(337.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
