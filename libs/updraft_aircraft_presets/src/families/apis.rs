use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "Apis",
    presets: &[
        Preset {
            id: "apis",
            name: "Apis",
            // The Apis has the same fuselage as the Apis Bee (AMS-Flight leaflet "Apis
            // AMS", September 2005, page 1), which is a single-seater (Flight Manual
            // and Maintenance Manual Apis/Bee, revision 1, November 2014, page 18).
            seats: Some(Seats::One { arm: None }),
            typical_empty_mass: Some(kg(135.)),
            configurations: &[PresetConfiguration {
                id: "13m",
                name: Some("13 m"),
                wing_area: Some(m2(10.36)),
                max_takeoff_mass: Some(kg(245.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.71, -2.43, 1.46),
                    kg(207.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "apis-bee",
            name: "Apis Bee",
            // Flight Manual and Maintenance Manual Apis/Bee, revision 1, November 2014,
            // page 18. Page 55 says that the arm depends on the pilot and the seat
            // back.
            seats: Some(Seats::One { arm: None }),
            typical_empty_mass: Some(kg(215.)),
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(12.24)),
                max_takeoff_mass: Some(kg(350.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.73, -2.8, 1.73),
                    kg(318.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
