use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "LS 1",
    presets: &[
        Preset {
            id: "ls-1",
            name: "LS 1",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((1.81, -2.61, 1.57), kg(292.))),
                wing_area: Some(m2(9.74)),
                max_takeoff_mass: Some(kg(390.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "ls-1-cd",
            name: "LS 1-cd",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((2.21, -3.08, 1.67), kg(292.))),
                wing_area: Some(m2(9.75)),
                max_takeoff_mass: Some(kg(400.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
    ],
};
