use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "AC-4 Russia",
    presets: &[Preset {
        id: "ac-4c-russia",
        name: "AC-4C Russia",
        alternative_names: &["AC-4", "AC-4C"],
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(7.7)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.07, -2.98, 1.73),
                kg(254.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
