use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Orlik",
    presets: &[
        Preset {
            id: "vt-16-orlik",
            name: "VT-16 Orlik",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((3.01, -4.11, 2.13), kg(335.))),
                wing_area: Some(m2(12.8)),
                max_takeoff_mass: Some(kg(345.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "vt-16-orlik-ii",
            name: "VT-16 Orlik II",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((2.51, -3.11, 1.61), kg(335.))),
                wing_area: Some(m2(12.8)),
                max_takeoff_mass: Some(kg(345.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
    ],
};
