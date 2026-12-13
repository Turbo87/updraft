use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Kestrel",
    presets: &[
        Preset {
            id: "kestrel",
            name: "Kestrel",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(11.6)),
                max_takeoff_mass: Some(kg(400.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.66, -2.73, 1.72),
                    kg(340.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "kestrel-17m",
            name: "Kestrel 17m",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(11.6)),
                max_takeoff_mass: Some(kg(400.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.56, -2.53, 1.61),
                    kg(383.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
