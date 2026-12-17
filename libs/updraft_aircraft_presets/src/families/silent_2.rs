use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "Silent 2",
    presets: &[
        Preset {
            id: "silent-2-electro",
            name: "Silent 2 Electro",
            // Product page of the Silent 2 Electro, Alisport, archived on 2017-10-03
            typical_empty_mass: Some(kg(200.)),
            // DAeC data sheet 61156.4, issue 5, January 2021, page 1
            seats: Some(Seats::One { arm: None }),
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(9.)),
                max_takeoff_mass: Some(kg(300.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.94, -3.55, 2.41),
                    kg(297.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "silent-2-targa",
            name: "Silent 2 Targa",
            // Brochure Silent 2 Targa and Silent 2 Comparison, Alisport, 2010, page 1,
            // without fuel
            typical_empty_mass: Some(kg(190.)),
            // DAeC data sheet 61156.3, issue 3, May 2011, page 1
            seats: Some(Seats::One { arm: None }),
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(8.9)),
                max_takeoff_mass: Some(kg(300.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.25, -1.46, 0.93),
                    kg(302.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
