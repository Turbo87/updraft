use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "SZD-55",
    presets: &[Preset {
        id: "szd-55",
        name: "SZD-55",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(9.6)),
            max_takeoff_mass: Some(kg(500.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.58, -2.46, 1.54),
                kg(288.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
