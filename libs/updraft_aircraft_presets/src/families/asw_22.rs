use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASW 22",
    presets: &[
        Preset {
            id: "asw-22",
            name: "ASW 22",
            configurations: &[
                PresetConfiguration {
                    id: "22m",
                    name: Some("22 m"),
                    wing_area: Some(m2(14.9)),
                    max_takeoff_mass: Some(kg(750.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.48, -2.39, 1.44),
                        kg(480.),
                    ))
                },
                PresetConfiguration {
                    id: "24m",
                    name: Some("24 m"),
                    wing_area: Some(m2(15.5)),
                    max_takeoff_mass: Some(kg(650.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.29, -1.81, 1.05),
                        kg(500.),
                    ))
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "asw-22-be",
            name: "ASW 22 BE",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(16.31)),
                max_takeoff_mass: Some(kg(810.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.09, -1.58, 0.96),
                    kg(555.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "asw-22-bl",
            name: "ASW 22 BL",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(16.67)),
                max_takeoff_mass: Some(kg(750.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.31, -1.86, 1.05),
                    kg(500.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "asw-22-ble",
            name: "ASW 22 BLE",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(16.31)),
                max_takeoff_mass: Some(kg(810.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.09, -1.58, 0.96),
                    kg(555.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
