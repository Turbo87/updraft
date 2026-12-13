use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Discus",
    presets: &[Preset {
        id: "discus",
        name: "Discus",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(10.58)),
            max_takeoff_mass: Some(kg(525.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.58, -2.46, 1.54),
                kg(349.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
