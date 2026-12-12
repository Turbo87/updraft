use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASG 29",
    presets: &[
        Preset {
            id: "asg-29",
            name: "ASG 29",
            configurations: &[
                PresetConfiguration {
                    id: "15m",
                    name: Some("15 m"),
                    polar: Some(Polar::from_coefficients((1.48, -2.4, 1.54), kg(322.))),
                    wing_area: Some(m2(9.2)),
                    max_takeoff_mass: Some(kg(550.)),
                    ..PresetConfiguration::EMPTY
                },
                PresetConfiguration {
                    id: "18m",
                    name: Some("18 m"),
                    polar: Some(Polar::from_coefficients((1.33, -2.03, 1.24), kg(388.))),
                    wing_area: Some(m2(10.5)),
                    max_takeoff_mass: Some(kg(600.)),
                    ..PresetConfiguration::EMPTY
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "asg-29-e",
            name: "ASG 29 E",
            configurations: &[
                PresetConfiguration {
                    id: "15m",
                    name: Some("15 m"),
                    polar: Some(Polar::from_coefficients((1.35, -2.4, 1.69), kg(350.))),
                    wing_area: Some(m2(9.2)),
                    max_takeoff_mass: Some(kg(550.)),
                    ..PresetConfiguration::EMPTY
                },
                PresetConfiguration {
                    id: "18m",
                    name: Some("18 m"),
                    polar: Some(Polar::from_coefficients((1.31, -2.07, 1.29), kg(409.))),
                    wing_area: Some(m2(10.5)),
                    max_takeoff_mass: Some(kg(600.)),
                    ..PresetConfiguration::EMPTY
                },
            ],
            ..Preset::EMPTY
        },
    ],
};
