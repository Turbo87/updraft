use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASW 20",
    presets: &[
        Preset {
            id: "asw-20",
            name: "ASW 20",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(10.5)),
                max_takeoff_mass: Some(kg(525.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.18, -1.53, 1.),
                    kg(315.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "asw-20-c",
            name: "ASW 20 C",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(10.5)),
                max_takeoff_mass: Some(kg(454.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.02, -1.26, 0.91),
                    kg(315.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
