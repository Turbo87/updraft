use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "IS-29",
    presets: &[Preset {
        id: "is-29d2",
        name: "IS-29D2",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(10.4)),
            max_takeoff_mass: Some(kg(360.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.81, -2.31, 1.29),
                kg(354.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
