use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Speed Astir",
    presets: &[Preset {
        id: "speed-astir",
        name: "Speed Astir",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(11.5)),
            max_takeoff_mass: Some(kg(515.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.37, -1.94, 1.31),
                kg(345.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
