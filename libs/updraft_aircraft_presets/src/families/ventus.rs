use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Ventus",
    presets: &[
        Preset {
            id: "ventus",
            name: "Ventus",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(9.51)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.21, -1.78, 1.2),
                    kg(314.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "ventus-a",
            name: "Ventus a",
            configurations: &[
                PresetConfiguration {
                    id: "15m",
                    name: Some("15 m"),
                    wing_area: Some(m2(9.5)),
                    max_takeoff_mass: Some(kg(525.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.39, -2.26, 1.51),
                        kg(313.),
                    ))
                },
                PresetConfiguration {
                    id: "16m",
                    name: Some("16 m"),
                    wing_area: Some(m2(10.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.29, -1.89, 1.2),
                        kg(330.),
                    ))
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "ventus-b",
            name: "Ventus b",
            configurations: &[
                PresetConfiguration {
                    id: "15m",
                    name: Some("15 m"),
                    wing_area: Some(m2(9.51)),
                    max_takeoff_mass: Some(kg(525.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.63, -2.68, 1.69),
                        kg(333.),
                    ))
                },
                PresetConfiguration {
                    id: "16m",
                    name: Some("16 m"),
                    wing_area: Some(m2(10.)),
                    max_takeoff_mass: Some(kg(430.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.29, -1.89, 1.2),
                        kg(330.),
                    ))
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "ventus-c",
            name: "Ventus c",
            configurations: &[
                PresetConfiguration {
                    id: "15m",
                    name: Some("15 m"),
                    wing_area: Some(m2(9.5)),
                    max_takeoff_mass: Some(kg(525.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.63, -2.68, 1.69),
                        kg(332.),
                    ))
                },
                PresetConfiguration {
                    id: "17m",
                    name: Some("17 m"),
                    wing_area: Some(m2(10.5)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.64, -2.47, 1.43),
                        kg(336.),
                    ))
                },
            ],
            ..Preset::EMPTY
        },
    ],
};
