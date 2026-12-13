use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASW 27",
    presets: &[Preset {
        id: "asw-27-b",
        name: "ASW 27 B",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(9.)),
            max_takeoff_mass: Some(kg(500.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.48, -2.4, 1.54),
                kg(315.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
