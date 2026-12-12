use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "DG-1000",
    presets: &[
        Preset {
            id: "dg-1000",
            name: "DG-1000",
            configurations: &[
                PresetConfiguration {
                    id: "18m",
                    name: Some("18 m"),
                    polar: Some(Polar::from_coefficients((2.51, -4.3, 2.48), kg(492.))),
                    wing_area: Some(m2(16.72)),
                    max_takeoff_mass: Some(kg(750.)),
                    ..PresetConfiguration::EMPTY
                },
                PresetConfiguration {
                    id: "20m",
                    name: Some("20 m"),
                    polar: Some(Polar::from_coefficients((2.66, -4.52, 2.45), kg(494.))),
                    wing_area: Some(m2(17.53)),
                    max_takeoff_mass: Some(kg(750.)),
                    ..PresetConfiguration::EMPTY
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "dg-1001m",
            name: "DG-1001M",
            configurations: &[PresetConfiguration {
                id: "default",
                polar: Some(Polar::from_coefficients((2.01, -4.16, 2.79), kg(750.))),
                wing_area: Some(m2(17.53)),
                max_takeoff_mass: Some(kg(780.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
    ],
};
