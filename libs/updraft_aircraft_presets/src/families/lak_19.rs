use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "LAK-19",
    presets: &[Preset {
        id: "lak-19",
        name: "LAK-19",
        configurations: &[
            PresetConfiguration {
                id: "15m",
                name: Some("15 m"),
                wing_area: Some(m2(9.06)),
                max_takeoff_mass: Some(kg(480.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.62, -2.5, 1.52),
                    kg(306.),
                ))
            },
            PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                wing_area: Some(m2(9.8)),
                max_takeoff_mass: Some(kg(480.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.24, -1.61, 0.97),
                    kg(310.),
                ))
            },
        ],
        ..Preset::EMPTY
    }],
};
