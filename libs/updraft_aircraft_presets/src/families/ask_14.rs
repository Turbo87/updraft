use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASK 14",
    presets: &[Preset {
        id: "ask-14",
        name: "ASK 14",
        configurations: &[PresetConfiguration {
            id: "default",
            polar: Some(Polar::from_coefficients((2.86, -3.8, 2.03), kg(330.))),
            wing_area: Some(m2(12.68)),
            max_takeoff_mass: Some(kg(360.)),
            ..PresetConfiguration::EMPTY
        }],
        ..Preset::EMPTY
    }],
};
