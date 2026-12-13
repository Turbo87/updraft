use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "DG-400",
    presets: &[Preset {
        id: "dg-400",
        name: "DG-400",
        configurations: &[
            PresetConfiguration {
                id: "15m",
                name: Some("15 m"),
                wing_area: Some(m2(10.)),
                max_takeoff_mass: Some(kg(480.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.13, -1.84, 1.4),
                    kg(390.),
                ))
            },
            PresetConfiguration {
                id: "17m",
                name: Some("17 m"),
                wing_area: Some(m2(10.6)),
                max_takeoff_mass: Some(kg(460.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.58, -2.72, 1.78),
                    kg(392.),
                ))
            },
        ],
        ..Preset::EMPTY
    }],
};
