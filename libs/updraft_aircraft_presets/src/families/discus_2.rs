use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Discus 2",
    presets: &[
        Preset {
            id: "discus-2",
            name: "Discus 2",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((2.14, -3.87, 2.38), kg(335.))),
                wing_area: Some(m2(10.16)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "discus-2c",
            name: "Discus 2c",
            configurations: &[PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                polar: Some(Polar::from_coefficients((1.87, -3.15, 1.85), kg(375.))),
                wing_area: Some(m2(11.36)),
                max_takeoff_mass: Some(kg(565.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "discus-2c-fes",
            name: "Discus 2c FES",
            configurations: &[
                PresetConfiguration {
                    id: "15m",
                    name: Some("15 m"),
                    polar: Some(Polar::from_coefficients((2.14, -3.87, 2.38), kg(335.))),
                    wing_area: Some(m2(10.16)),
                    max_takeoff_mass: Some(kg(525.)),
                    ..PresetConfiguration::EMPTY
                },
                PresetConfiguration {
                    id: "18m",
                    name: Some("18 m"),
                    polar: Some(Polar::from_coefficients((1.87, -3.15, 1.85), kg(375.))),
                    wing_area: Some(m2(11.36)),
                    max_takeoff_mass: Some(kg(565.)),
                    ..PresetConfiguration::EMPTY
                },
            ],
            ..Preset::EMPTY
        },
    ],
};
