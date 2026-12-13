use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Antares 18",
    presets: &[
        Preset {
            id: "antares-18s",
            name: "Antares 18S",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(10.97)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (2.06, -4.09, 2.57),
                    kg(351.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "antares-18t",
            name: "Antares 18T",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(10.97)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.24, -1.96, 1.26),
                    kg(395.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
