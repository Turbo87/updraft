use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Nimbus 2",
    presets: &[
        Preset {
            id: "nimbus-2",
            name: "Nimbus 2",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(14.39)),
                max_takeoff_mass: Some(kg(650.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.41, -2.1, 1.28),
                    kg(432.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "nimbus-2c",
            name: "Nimbus 2C",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(14.41)),
                max_takeoff_mass: Some(kg(657.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.5, -2.25, 1.34),
                    kg(432.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
