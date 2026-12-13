use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Ventus 2",
    presets: &[
        Preset {
            id: "ventus-2",
            name: "Ventus 2",
            configurations: &[
                PresetConfiguration {
                    id: "15m",
                    name: Some("15 m"),
                    wing_area: Some(m2(9.67)),
                    max_takeoff_mass: Some(kg(525.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.28, -2.21, 1.53),
                        kg(338.),
                    ))
                },
                PresetConfiguration {
                    id: "18m",
                    name: Some("18 m"),
                    wing_area: Some(m2(11.03)),
                    max_takeoff_mass: Some(kg(600.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.05, -1.42, 0.93),
                        kg(375.),
                    ))
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "ventus-2cm",
            name: "Ventus 2cM",
            configurations: &[PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                wing_area: Some(m2(11.03)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (0.99, -1.42, 0.98),
                    kg(430.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "ventus-2cxm",
            name: "Ventus 2cxM",
            configurations: &[PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                wing_area: Some(m2(11.03)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.7, -2.98, 1.86),
                    kg(430.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "ventus-2cxt",
            name: "Ventus 2cxT",
            configurations: &[PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                wing_area: Some(m2(11.03)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.19, -1.78, 1.15),
                    kg(455.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
