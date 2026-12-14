use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Antares 23",
    presets: &[
        Preset {
            id: "antares-23e",
            name: "Antares 23E",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(14.75)),
                max_takeoff_mass: Some(kg(850.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (0.74, -1.26, 1.),
                    kg(560.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "antares-23t",
            name: "Antares 23T",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(14.75)),
                max_takeoff_mass: Some(kg(850.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (0.9, -1.29, 0.86),
                    kg(500.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
