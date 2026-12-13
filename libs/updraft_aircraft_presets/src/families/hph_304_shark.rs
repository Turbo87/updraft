use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "HpH 304 Shark",
    presets: &[
        Preset {
            id: "hph-304-s",
            name: "HpH 304 S",
            alternative_names: &["HPH 304S Shark"],
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(11.8)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.97, -3.22, 1.78),
                    kg(400.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "hph-304-sj",
            name: "HpH 304 SJ",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(11.8)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.97, -3.22, 1.78),
                    kg(400.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "hph-304-m",
            name: "HpH 304 M",
            alternative_names: &["HPH 304 MS"],
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(11.8)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.97, -3.22, 1.78),
                    kg(400.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "hph-304-es",
            name: "HpH 304 eS",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(11.8)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.59, -2.68, 1.68),
                    kg(425.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
