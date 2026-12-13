use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Jantar Standard",
    presets: &[
        Preset {
            id: "jantar-standard-2",
            name: "Jantar Standard 2",
            alternative_names: &[
                "SZD-48 Jantar Std 2",
                "SZD-48-1 Jantar Std 2",
                "Jantar Std 2",
            ],
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(10.66)),
                max_takeoff_mass: Some(kg(535.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (2.42, -3.85, 2.18),
                    kg(320.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "jantar-standard-3",
            name: "Jantar Standard 3",
            alternative_names: &["SZD-48-3 Jantar Std 3", "Jantar Std 3"],
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(10.66)),
                max_takeoff_mass: Some(kg(540.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.54, -2.32, 1.5),
                    kg(326.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
