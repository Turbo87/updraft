use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Pilatus B4",
    presets: &[Preset {
        id: "pilatus-b4",
        name: "Pilatus B4",
        configurations: &[PresetConfiguration {
            id: "default",
            polar: Some(Polar::from_coefficients((2.34, -2.79, 1.56), kg(242.))),
            wing_area: Some(m2(14.)),
            max_takeoff_mass: Some(kg(350.)),
            ..PresetConfiguration::EMPTY
        }],
        ..Preset::EMPTY
    }],
};
