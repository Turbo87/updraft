use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Apis",
    presets: &[
        Preset {
            id: "apis",
            name: "Apis",
            configurations: &[PresetConfiguration {
                id: "13m",
                name: Some("13 m"),
                wing_area: Some(m2(10.36)),
                max_takeoff_mass: Some(kg(245.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.71, -2.43, 1.46),
                    kg(207.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "apis-bee",
            name: "Apis Bee",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(12.24)),
                max_takeoff_mass: Some(kg(350.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.73, -2.8, 1.73),
                    kg(318.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
