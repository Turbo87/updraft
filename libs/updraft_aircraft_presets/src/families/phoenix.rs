use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Phoenix",
    presets: &[Preset {
        id: "phoenix-u-15",
        name: "Phoenix U-15",
        configurations: &[PresetConfiguration {
            id: "default",
            polar: Some(Polar::from_coefficients((2.99, -4.77, 2.66), kg(420.))),
            wing_area: Some(m2(12.36)),
            max_takeoff_mass: Some(kg(600.)),
            ..PresetConfiguration::EMPTY
        }],
        ..Preset::EMPTY
    }],
};
