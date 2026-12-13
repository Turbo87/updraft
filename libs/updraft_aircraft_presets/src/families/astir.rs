use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Astir",
    presets: &[
        Preset {
            id: "astir-cs",
            name: "Astir CS",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(12.4)),
                max_takeoff_mass: Some(kg(450.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (2.04, -3.09, 1.86),
                    kg(372.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "club-astir",
            name: "Club Astir",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(12.4)),
                max_takeoff_mass: Some(kg(450.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (2.11, -2.94, 1.68),
                    kg(372.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "g-102-club",
            name: "G 102 Club",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(12.4)),
                max_takeoff_mass: Some(kg(380.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.69, -2.03, 1.22),
                    kg(372.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "jeans-astir",
            name: "Jeans Astir",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(12.4)),
                max_takeoff_mass: Some(kg(380.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.78, -2.41, 1.51),
                    kg(372.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
