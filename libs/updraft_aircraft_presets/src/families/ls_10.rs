use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "LS 10",
    presets: &[Preset {
        id: "ls-10-s",
        name: "LS 10-s",
        configurations: &[
            PresetConfiguration {
                id: "15m",
                name: Some("15 m"),
                wing_area: Some(m2(10.4)),
                max_takeoff_mass: Some(kg(540.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.44, -2.35, 1.55),
                    kg(374.),
                ))
            },
            PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                wing_area: Some(m2(11.45)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.45, -2.36, 1.49),
                    kg(378.),
                ))
            },
        ],
        ..Preset::EMPTY
    }],
};
