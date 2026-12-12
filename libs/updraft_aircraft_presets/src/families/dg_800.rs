use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "DG-800",
    presets: &[
        Preset {
            id: "dg-800",
            name: "DG-800",
            configurations: &[
                PresetConfiguration {
                    id: "15m",
                    name: Some("15 m"),
                    polar: Some(Polar::from_coefficients((0.92, -1.11, 0.81), kg(395.))),
                    wing_area: Some(m2(10.68)),
                    max_takeoff_mass: Some(kg(525.)),
                    ..PresetConfiguration::EMPTY
                },
                PresetConfiguration {
                    id: "18m",
                    name: Some("18 m"),
                    polar: Some(Polar::from_coefficients((1.05, -1.42, 0.93), kg(402.))),
                    wing_area: Some(m2(11.81)),
                    max_takeoff_mass: Some(kg(525.)),
                    ..PresetConfiguration::EMPTY
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "dg-808",
            name: "DG-808",
            configurations: &[PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                polar: Some(Polar::from_coefficients((1.05, -1.42, 0.93), kg(402.))),
                wing_area: Some(m2(11.81)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "dg-808b",
            name: "DG-808B",
            configurations: &[PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                polar: Some(Polar::from_coefficients((1.05, -1.42, 0.93), kg(402.))),
                wing_area: Some(m2(11.81)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "dg-808c",
            name: "DG-808C",
            configurations: &[PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                polar: Some(Polar::from_coefficients((1.05, -1.42, 0.93), kg(402.))),
                wing_area: Some(m2(11.81)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::EMPTY
            }],
            ..Preset::EMPTY
        },
    ],
};
