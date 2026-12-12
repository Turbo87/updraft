use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Carat",
    presets: &[Preset {
        id: "carat",
        name: "Carat",
        configurations: &[PresetConfiguration {
            id: "default",
            polar: Some(Polar::from_coefficients((2.33, -4.1, 2.6), kg(423.))),
            wing_area: Some(m2(10.58)),
            max_takeoff_mass: Some(kg(490.)),
            ..PresetConfiguration::EMPTY
        }],
        ..Preset::EMPTY
    }],
};
