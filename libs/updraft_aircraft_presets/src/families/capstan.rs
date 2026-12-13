use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Capstan",
    presets: &[Preset {
        id: "t-49b-capstan",
        name: "T.49B Capstan",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(20.43)),
            max_takeoff_mass: Some(kg(567.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.97, -3.59, 1.71),
                kg(566.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
