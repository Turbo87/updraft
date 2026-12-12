use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "DG-500",
    presets: &[
        Preset {
            id: "dg-500-trainer",
            name: "DG-500 Trainer",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((1.51, -2.44, 1.61), kg(465.))),
                wing_area: Some(m2(16.6)),
                max_takeoff_mass: Some(kg(615.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "dg-500-20",
            name: "DG-500/20",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((1.47, -2.35, 1.51), kg(528.))),
                wing_area: Some(m2(17.6)),
                max_takeoff_mass: Some(kg(750.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "dg-500-22",
            name: "DG-500/22",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((2.06, -3.38, 1.93), kg(530.))),
                wing_area: Some(m2(18.29)),
                max_takeoff_mass: Some(kg(750.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "dg-500m",
            name: "DG-500M",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((1.44, -2.27, 1.44), kg(640.))),
                wing_area: Some(m2(18.3)),
                max_takeoff_mass: Some(kg(825.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
    ],
};
