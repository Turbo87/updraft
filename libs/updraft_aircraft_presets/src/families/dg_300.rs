use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "DG-300",
    presets: &[Preset {
        id: "dg-300",
        name: "DG-300",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(10.27)),
            max_takeoff_mass: Some(kg(450.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.65, -2.55, 1.58),
                kg(308.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
