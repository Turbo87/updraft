use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "EB 29",
    presets: &[
        Preset {
            id: "eb-29",
            name: "EB 29",
            configurations: &[
                PresetConfiguration {
                    id: "25-3m",
                    name: Some("25.3 m"),
                    wing_area: Some(m2(15.4)),
                    max_takeoff_mass: Some(kg(900.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (0.55, -0.63, 0.54),
                        kg(700.),
                    ))
                },
                PresetConfiguration {
                    id: "28-3m",
                    name: Some("28.3 m"),
                    wing_area: Some(m2(16.5)),
                    max_takeoff_mass: Some(kg(900.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (0.62, -0.74, 0.55),
                        kg(700.),
                    ))
                },
                PresetConfiguration {
                    id: "29-3m",
                    name: Some("29.3 m"),
                    wing_area: Some(m2(16.8)),
                    max_takeoff_mass: Some(kg(900.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (0.56, -0.59, 0.47),
                        kg(700.),
                    ))
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "eb-29r",
            name: "EB 29R",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(14.9)),
                max_takeoff_mass: Some(kg(850.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (0.63, -0.58, 0.42),
                    kg(700.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
