use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "DG-600",
    presets: &[Preset {
        id: "dg-600",
        name: "DG-600",
        configurations: &[
            PresetConfiguration {
                id: "15m",
                name: Some("15 m"),
                wing_area: Some(m2(10.95)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.31, -2.09, 1.38),
                    kg(339.),
                ))
            },
            PresetConfiguration {
                id: "17m",
                name: Some("17 m"),
                wing_area: Some(m2(11.59)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.64, -2.47, 1.43),
                    kg(336.),
                ))
            },
            PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                wing_area: Some(m2(11.81)),
                max_takeoff_mass: Some(kg(480.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.64, -2.47, 1.43),
                    kg(366.),
                ))
            },
        ],
        ..Preset::EMPTY
    }],
};
