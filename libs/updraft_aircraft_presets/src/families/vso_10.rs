use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "VSO 10",
    presets: &[
        Preset {
            id: "vso-10b-rg",
            name: "VSO 10B RG",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(12.)),
                max_takeoff_mass: Some(kg(380.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (2.47, -3.87, 2.17),
                    kg(347.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "vso-10c-rg",
            name: "VSO 10C RG",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(12.)),
                max_takeoff_mass: Some(kg(380.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (3.17, -5.42, 3.1),
                    kg(347.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
