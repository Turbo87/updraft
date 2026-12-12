use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Hornet",
    presets: &[Preset {
        id: "hornet",
        name: "Hornet",
        configurations: &[PresetConfiguration {
            id: "default",
            polar: Some(Polar::from_coefficients((1.7, -2.44, 1.47), kg(333.))),
            wing_area: Some(m2(9.8)),
            max_takeoff_mass: Some(kg(420.)),
            ..PresetConfiguration::EMPTY
        }],
        ..Preset::EMPTY
    }],
};
