use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "LS 3",
    presets: &[Preset {
        id: "ls-3",
        name: "LS 3",
        configurations: &[
            PresetConfiguration {
                id: "15m",
                name: Some("15 m"),
                wing_area: Some(m2(10.5)),
                max_takeoff_mass: Some(kg(471.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.61, -2.5, 1.6),
                    kg(315.),
                ))
            },
            PresetConfiguration {
                id: "17m",
                name: Some("17 m"),
                wing_area: Some(m2(10.5)),
                max_takeoff_mass: Some(kg(472.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (2.26, -3.79, 2.15),
                    kg(364.),
                ))
            },
        ],
        ..Preset::EMPTY
    }],
};
