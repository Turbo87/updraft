use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASH 30",
    presets: &[Preset {
        id: "ash-30-mi",
        name: "ASH 30 Mi",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(17.17)),
            max_takeoff_mass: Some(kg(850.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (0.81, -1.29, 0.96),
                kg(831.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
