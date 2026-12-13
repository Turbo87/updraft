use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Cobra",
    presets: &[Preset {
        id: "cobra",
        name: "Cobra",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(11.6)),
            max_takeoff_mass: Some(kg(405.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.08, -3.41, 2.07),
                kg(348.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
