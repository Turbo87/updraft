use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Mini Nimbus",
    presets: &[Preset {
        id: "mini-nimbus",
        name: "Mini Nimbus",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(9.86)),
            max_takeoff_mass: Some(kg(450.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.24, -1.58, 1.03),
                kg(325.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
