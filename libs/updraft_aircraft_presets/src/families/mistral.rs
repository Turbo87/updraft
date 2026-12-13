use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Mistral",
    presets: &[Preset {
        id: "mistral",
        name: "Mistral",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(10.9)),
            max_takeoff_mass: Some(kg(350.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.14, -2.98, 2.03),
                kg(327.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
