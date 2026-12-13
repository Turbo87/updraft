use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Nimbus 4",
    presets: &[
        Preset {
            id: "nimbus-4",
            name: "Nimbus 4",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(17.86)),
                max_takeoff_mass: Some(kg(750.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.09, -1.58, 0.96),
                    kg(732.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "nimbus-4t",
            name: "Nimbus 4T",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(17.86)),
                max_takeoff_mass: Some(kg(800.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.42, -2.4, 1.44),
                    kg(607.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "nimbus-4m",
            name: "Nimbus 4M",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(17.8)),
                max_takeoff_mass: Some(kg(800.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.18, -1.75, 1.04),
                    kg(605.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "nimbus-4d",
            name: "Nimbus 4D",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(17.96)),
                max_takeoff_mass: Some(kg(750.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.05, -1.69, 1.11),
                    kg(754.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "nimbus-4dt",
            name: "Nimbus 4DT",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(17.96)),
                max_takeoff_mass: Some(kg(820.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.05, -1.69, 1.11),
                    kg(754.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "nimbus-4dm",
            name: "Nimbus 4DM",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(17.96)),
                max_takeoff_mass: Some(kg(820.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.05, -1.69, 1.11),
                    kg(754.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
