use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Glasflügel 304",
    presets: &[
        Preset {
            id: "h-304",
            name: "H 304",
            alternative_names: &["Glasflugel 304", "Glasfluegel 304"],
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(9.9)),
                max_takeoff_mass: Some(kg(450.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.15, -1.57, 1.2),
                    kg(297.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "hph-304-c",
            name: "HpH 304 C",
            alternative_names: &["HPH 304C Wasp"],
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(9.9)),
                max_takeoff_mass: Some(kg(450.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (2.36, -3.81, 2.14),
                    kg(350.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "hph-304-cz",
            name: "HpH 304 CZ",
            alternative_names: &["HPH 304CZ-17", "304 CZ"],
            configurations: &[
                PresetConfiguration {
                    id: "15m",
                    name: Some("15 m"),
                    wing_area: Some(m2(9.88)),
                    max_takeoff_mass: Some(kg(450.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.54, -2.42, 1.56),
                        kg(356.),
                    ))
                },
                PresetConfiguration {
                    id: "17m",
                    name: Some("17 m"),
                    wing_area: Some(m2(9.88)),
                    max_takeoff_mass: Some(kg(450.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.38, -1.9, 1.16),
                        kg(346.),
                    ))
                },
            ],
            ..Preset::EMPTY
        },
    ],
};
