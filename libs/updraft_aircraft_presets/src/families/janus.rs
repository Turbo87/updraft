use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Janus",
    presets: &[
        Preset {
            id: "janus-b",
            name: "Janus B",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(16.6)),
                max_takeoff_mass: Some(kg(621.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.58, -2.44, 1.57),
                    kg(498.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "janus-c",
            name: "Janus C",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(17.3)),
                max_takeoff_mass: Some(kg(700.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.62, -2.67, 1.72),
                    kg(519.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "janus-cm",
            name: "Janus CM",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(17.3)),
                max_takeoff_mass: Some(kg(700.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.56, -2.96, 2.1),
                    kg(675.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
