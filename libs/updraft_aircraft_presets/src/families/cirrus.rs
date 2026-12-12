use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Cirrus",
    presets: &[
        Preset {
            id: "cirrus",
            name: "Cirrus",
            configurations: &[PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                polar: Some(Polar::from_coefficients((2.3, -3.46, 1.9), kg(378.))),
                wing_area: Some(m2(12.6)),
                max_takeoff_mass: Some(kg(400.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "cirrus-l265",
            name: "Cirrus L265",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((1.29, -1.36, 0.77), kg(378.))),
                wing_area: Some(m2(12.6)),
                max_takeoff_mass: Some(kg(400.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
    ],
};
