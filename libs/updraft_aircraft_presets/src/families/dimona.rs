use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Dimona",
    presets: &[Preset {
        id: "dimona",
        name: "Dimona",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(15.24)),
            max_takeoff_mass: Some(kg(740.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.41, -3.7, 2.58),
                kg(457.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
