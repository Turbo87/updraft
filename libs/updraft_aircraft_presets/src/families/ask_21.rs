use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASK 21",
    presets: &[Preset {
        id: "ask-21",
        name: "ASK 21",
        configurations: &[PresetConfiguration {
            id: "default",
            polar: Some(Polar::from_coefficients((2.5, -4.08, 2.4), kg(538.))),
            wing_area: Some(m2(17.95)),
            max_takeoff_mass: Some(kg(600.)),
            ..PresetConfiguration::EMPTY
        }],
        ..Preset::EMPTY
    }],
};
