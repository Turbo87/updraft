use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Sinus",
    presets: &[Preset {
        id: "sinus",
        name: "Sinus",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(12.26)),
            max_takeoff_mass: Some(kg(450.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.48, -3.85, 2.38),
                kg(450.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
