use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "LS 7",
    presets: &[Preset {
        id: "ls-7",
        name: "LS 7",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(9.74)),
            max_takeoff_mass: Some(kg(541.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.78, -3.03, 1.93),
                kg(292.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
