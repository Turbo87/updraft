use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "SGS 1-26",
    presets: &[
        Preset {
            id: "sgs-1-26",
            name: "SGS 1-26",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(14.8)),
                max_takeoff_mass: Some(kg(261.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (3.45, -3.87, 1.9),
                    kg(444.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "sgs-1-26e",
            name: "SGS 1-26E",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(14.9)),
                max_takeoff_mass: Some(kg(318.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (3.43, -4.48, 2.4),
                    kg(447.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
