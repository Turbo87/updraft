use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Taurus",
    presets: &[Preset {
        id: "taurus",
        name: "Taurus",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(12.33)),
            max_takeoff_mass: Some(kg(472.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.24, -4.31, 2.78),
                kg(358.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
