use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Nimbus 3",
    presets: &[
        Preset {
            id: "nimbus-3",
            name: "Nimbus 3",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((0.9, -1.15, 0.76), kg(685.))),
                wing_area: Some(m2(16.7)),
                max_takeoff_mass: Some(kg(700.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "nimbus-3d",
            name: "Nimbus 3D",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((0.9, -1.15, 0.76), kg(741.))),
                wing_area: Some(m2(16.85)),
                max_takeoff_mass: Some(kg(750.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
    ],
};
