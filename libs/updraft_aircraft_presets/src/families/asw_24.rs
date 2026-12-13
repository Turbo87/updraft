use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASW 24",
    presets: &[Preset {
        id: "asw-24",
        name: "ASW 24",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(10.)),
            max_takeoff_mass: Some(kg(500.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.58, -2.21, 1.27),
                kg(310.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
