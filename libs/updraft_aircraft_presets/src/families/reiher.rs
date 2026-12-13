use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Reiher",
    presets: &[Preset {
        id: "reiher",
        name: "Reiher",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(19.)),
            max_takeoff_mass: Some(kg(450.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (3.37, -3.51, 1.42),
                kg(420.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
