use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Phoebus",
    presets: &[
        Preset {
            id: "phoebus-a",
            name: "Phoebus A",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(13.16)),
                max_takeoff_mass: Some(kg(350.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.28, -1.43, 1.35),
                    kg(395.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "phoebus-b",
            name: "Phoebus B",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(13.1)),
                max_takeoff_mass: Some(kg(350.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.34, -2.16, 1.39),
                    kg(327.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "phoebus-c",
            name: "Phoebus C",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(14.06)),
                max_takeoff_mass: Some(kg(350.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.28, -1.43, 0.85),
                    kg(337.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
