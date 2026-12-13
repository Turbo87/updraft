use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Standard Cirrus",
    presets: &[Preset {
        id: "standard-cirrus",
        name: "Standard Cirrus",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(10.)),
            max_takeoff_mass: Some(kg(390.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.71, -2.43, 1.46),
                kg(300.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
