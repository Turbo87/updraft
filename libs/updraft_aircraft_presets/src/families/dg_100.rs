use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "DG-100",
    presets: &[Preset {
        id: "dg-100",
        name: "DG-100",
        configurations: &[PresetConfiguration {
            id: "default",
            polar: Some(Polar::from_coefficients((1.94, -2.9, 1.69), kg(308.))),
            wing_area: Some(m2(11.)),
            max_takeoff_mass: Some(kg(418.)),
            ..PresetConfiguration::EMPTY
        }],
        ..Preset::EMPTY
    }],
};
