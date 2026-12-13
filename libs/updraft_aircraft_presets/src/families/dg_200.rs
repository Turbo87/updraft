use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "DG-200",
    presets: &[Preset {
        id: "dg-200",
        name: "DG-200",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(10.)),
            max_takeoff_mass: Some(kg(450.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.15, -1.64, 1.17),
                kg(320.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
