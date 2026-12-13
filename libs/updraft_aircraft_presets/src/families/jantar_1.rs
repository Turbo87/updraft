use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Jantar 1",
    presets: &[Preset {
        id: "jantar-1",
        name: "Jantar 1",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(13.38)),
            max_takeoff_mass: Some(kg(515.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (3.01, -5.57, 3.23),
                kg(401.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
