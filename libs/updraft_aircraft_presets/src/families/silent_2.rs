use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Silent 2",
    presets: &[
        Preset {
            id: "silent-2-electro",
            name: "Silent 2 Electro",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(9.)),
                max_takeoff_mass: Some(kg(300.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.94, -3.55, 2.41),
                    kg(297.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "silent-2-targa",
            name: "Silent 2 Targa",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(8.9)),
                max_takeoff_mass: Some(kg(300.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.25, -1.46, 0.93),
                    kg(302.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
