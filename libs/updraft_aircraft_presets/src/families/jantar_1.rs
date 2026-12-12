use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Jantar 1",
    presets: &[Preset {
        id: "jantar-1",
        name: "Jantar 1",
        configurations: &[PresetConfiguration {
            id: "default",
            polar: Some(Polar::from_coefficients((3.01, -5.57, 3.23), kg(401.))),
            wing_area: Some(m2(13.38)),
            max_takeoff_mass: Some(kg(515.)),
            ..PresetConfiguration::EMPTY
        }],
        ..Preset::EMPTY
    }],
};
