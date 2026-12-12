use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASH 26",
    presets: &[
        Preset {
            id: "ash-26",
            name: "ASH 26",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((1.05, -1.42, 0.93), kg(420.))),
                wing_area: Some(m2(11.68)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "ash-26-e",
            name: "ASH 26 E",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((1.46, -2.53, 1.64), kg(397.))),
                wing_area: Some(m2(11.68)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
    ],
};
