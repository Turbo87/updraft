use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Pirat",
    presets: &[Preset {
        id: "pirat",
        name: "Pirat",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(13.8)),
            max_takeoff_mass: Some(kg(370.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.29, -2.62, 1.36),
                kg(414.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
