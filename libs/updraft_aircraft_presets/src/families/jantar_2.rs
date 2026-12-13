use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Jantar 2",
    presets: &[Preset {
        id: "jantar-2b",
        name: "Jantar 2B",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(14.25)),
            max_takeoff_mass: Some(kg(476.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.57, -2.36, 1.35),
                kg(427.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
