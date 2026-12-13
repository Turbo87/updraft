use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Mosquito",
    presets: &[Preset {
        id: "mosquito",
        name: "Mosquito",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(9.85)),
            max_takeoff_mass: Some(kg(450.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.13, -1.28, 0.83),
                kg(335.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
