use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASK 13",
    presets: &[Preset {
        id: "ask-13",
        name: "ASK 13",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(17.5)),
            max_takeoff_mass: Some(kg(480.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (3.02, -4.36, 2.38),
                kg(525.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
