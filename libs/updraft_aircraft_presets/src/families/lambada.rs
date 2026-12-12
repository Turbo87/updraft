use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Lambada",
    presets: &[Preset {
        id: "ufm-13-lambada",
        name: "UFM-13 Lambada",
        configurations: &[
            PresetConfiguration {
                id: "13m",
                name: Some("13 m"),
                polar: Some(Polar::from_coefficients((3.61, -5.09, 2.86), kg(350.))),
                wing_area: Some(m2(12.2)),
                max_takeoff_mass: Some(kg(472.)),
                ..PresetConfiguration::EMPTY
            },
            PresetConfiguration {
                id: "15m",
                name: Some("15 m"),
                polar: Some(Polar::from_coefficients((2.97, -4.29, 2.56), kg(450.))),
                wing_area: Some(m2(12.9)),
                max_takeoff_mass: Some(kg(472.)),
                ..PresetConfiguration::EMPTY
            },
        ],
        ..Preset::EMPTY
    }],
};
