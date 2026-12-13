use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Diana 2",
    presets: &[Preset {
        id: "diana-2",
        name: "Diana 2",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(8.66)),
            max_takeoff_mass: Some(kg(500.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.57, -2.32, 1.33),
                kg(242.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
