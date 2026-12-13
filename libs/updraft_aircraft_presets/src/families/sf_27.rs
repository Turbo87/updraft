use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "SF 27",
    presets: &[
        Preset {
            id: "sf-27",
            name: "SF 27",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(13.)),
                max_takeoff_mass: Some(kg(320.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (3.64, -5.72, 2.89),
                    kg(390.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "sf-27m",
            name: "SF 27M",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(12.)),
                max_takeoff_mass: Some(kg(320.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.59, -2.28, 1.51),
                    kg(360.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
