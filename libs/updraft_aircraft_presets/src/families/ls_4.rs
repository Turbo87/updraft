use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "LS 4",
    presets: &[Preset {
        id: "ls-4",
        name: "LS 4",
        configurations: &[PresetConfiguration {
            id: "default",
            polar: Some(Polar::from_coefficients((1.94, -3.35, 2.1), kg(315.))),
            wing_area: Some(m2(10.5)),
            ..PresetConfiguration::EMPTY
        }],
        ..Preset::EMPTY
    }],
};
