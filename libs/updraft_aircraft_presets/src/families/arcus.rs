use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Arcus",
    presets: &[
        Preset {
            id: "arcus",
            name: "Arcus",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((0.91, -1.43, 1.12), kg(700.))),
                wing_area: Some(m2(15.6)),
                max_takeoff_mass: Some(kg(800.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "arcus-m",
            name: "Arcus M",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((0.91, -1.43, 1.12), kg(700.))),
                wing_area: Some(m2(15.6)),
                max_takeoff_mass: Some(kg(800.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "arcus-t",
            name: "Arcus T",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((0.91, -1.43, 1.12), kg(700.))),
                wing_area: Some(m2(15.6)),
                max_takeoff_mass: Some(kg(800.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
    ],
};
