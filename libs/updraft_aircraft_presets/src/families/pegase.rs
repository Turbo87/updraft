use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Pegase",
    presets: &[Preset {
        id: "pegase",
        name: "Pegase",
        configurations: &[PresetConfiguration {
            id: "default",
            polar: Some(Polar::from_coefficients((1.86, -2.66, 1.52), kg(336.))),
            wing_area: Some(m2(10.5)),
            max_takeoff_mass: Some(kg(455.)),
            ..PresetConfiguration::EMPTY
        }],
        ..Preset::EMPTY
    }],
};
