use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASW 15",
    presets: &[Preset {
        id: "asw-15",
        name: "ASW 15",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(11.)),
            max_takeoff_mass: Some(kg(408.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.04, -2.9, 1.66),
                kg(330.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
