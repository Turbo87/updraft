use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "SF 34",
    presets: &[Preset {
        id: "sf-34",
        name: "SF 34",
        configurations: &[PresetConfiguration {
            id: "default",
            polar: Some(Polar::from_coefficients((1.8, -2.6, 1.65), kg(444.))),
            wing_area: Some(m2(14.8)),
            max_takeoff_mass: Some(kg(540.)),
            ..PresetConfiguration::EMPTY
        }],
        ..Preset::EMPTY
    }],
};
