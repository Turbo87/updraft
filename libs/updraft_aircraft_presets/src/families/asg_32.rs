use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASG 32",
    presets: &[Preset {
        id: "asg-32-mi",
        name: "ASG 32 Mi",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(15.7)),
            max_takeoff_mass: Some(kg(850.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.25, -2.02, 1.38),
                kg(650.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
