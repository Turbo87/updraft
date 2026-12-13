use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Perkoz",
    presets: &[Preset {
        id: "szd-54-2-perkoz",
        name: "SZD-54-2 Perkoz",
        configurations: &[
            PresetConfiguration {
                id: "17-5m",
                name: Some("17.5 m"),
                wing_area: Some(m2(16.36)),
                max_takeoff_mass: Some(kg(590.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (4.89, -8.41, 4.34),
                    kg(437.),
                ))
            },
            PresetConfiguration {
                id: "20m",
                name: Some("20 m"),
                wing_area: Some(m2(17.29)),
                max_takeoff_mass: Some(kg(615.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (4.9, -8.17, 4.03),
                    kg(442.),
                ))
            },
        ],
        ..Preset::EMPTY
    }],
};
