use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASK 23",
    presets: &[Preset {
        id: "ask-23",
        name: "ASK 23",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(12.9)),
            max_takeoff_mass: Some(kg(360.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.15, -3.04, 1.74),
                kg(387.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
