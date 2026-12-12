use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASH 25",
    presets: &[
        Preset {
            id: "ash-25",
            name: "ASH 25",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((1.05, -1.69, 1.11), kg(685.))),
                wing_area: Some(m2(16.31)),
                max_takeoff_mass: Some(kg(750.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "ash-25-e",
            name: "ASH 25 E",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((1.05, -1.69, 1.11), kg(693.))),
                wing_area: Some(m2(16.5)),
                max_takeoff_mass: Some(kg(750.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
    ],
};
