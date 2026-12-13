use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASW 19",
    presets: &[Preset {
        id: "asw-19",
        name: "ASW 19",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(11.)),
            max_takeoff_mass: Some(kg(408.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.66, -2.36, 1.45),
                kg(330.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
