use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Ventus 3",
    presets: &[
        Preset {
            id: "ventus-3-fes",
            name: "Ventus 3 FES",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((1.7, -2.98, 1.86), kg(430.))),
                wing_area: Some(m2(10.84)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "ventus-3m",
            name: "Ventus 3M",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((1.7, -2.98, 1.86), kg(430.))),
                wing_area: Some(m2(10.84)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "ventus-3t",
            name: "Ventus 3T",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((1.7, -2.98, 1.86), kg(430.))),
                wing_area: Some(m2(10.84)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
    ],
};
