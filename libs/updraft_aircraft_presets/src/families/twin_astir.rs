use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Twin Astir",
    presets: &[
        Preset {
            id: "twin-astir-i",
            name: "Twin Astir I",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(17.89)),
                max_takeoff_mass: Some(kg(676.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.92, -3.16, 2.03),
                    kg(536.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "twin-astir-ii",
            name: "Twin Astir II",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(17.8)),
                max_takeoff_mass: Some(kg(580.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.61, -1.95, 1.2),
                    kg(534.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "twin-astir-iii",
            name: "Twin Astir III",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(17.5)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.92, -2.75, 1.6),
                    kg(525.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "g-103-acro",
            name: "G 103 Acro",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(17.8)),
                max_takeoff_mass: Some(kg(580.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (2.15, -3.23, 1.84),
                    kg(570.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "g-103-c-iii-sl",
            name: "G 103 C III SL",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(17.52)),
                max_takeoff_mass: Some(kg(710.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (2.54, -4.64, 2.8),
                    kg(579.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
