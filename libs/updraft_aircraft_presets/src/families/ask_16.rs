use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASK 16",
    presets: &[Preset {
        id: "ask-16",
        name: "ASK 16",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(19.)),
            max_takeoff_mass: Some(kg(750.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (3.08, -4.83, 2.89),
                kg(700.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
