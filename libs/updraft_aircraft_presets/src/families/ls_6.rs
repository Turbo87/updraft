use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "LS 6",
    presets: &[Preset {
        id: "ls-6",
        name: "LS 6",
        configurations: &[
            PresetConfiguration {
                id: "15m",
                name: Some("15 m"),
                wing_area: Some(m2(10.5)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.3, -1.93, 1.31),
                    kg(346.),
                ))
            },
            PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                wing_area: Some(m2(11.4)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.05, -1.42, 0.93),
                    kg(365.),
                ))
            },
        ],
        ..Preset::EMPTY
    }],
};
