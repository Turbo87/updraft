use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Junior",
    presets: &[Preset {
        id: "szd-51-1-junior",
        name: "SZD-51-1 Junior",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(12.51)),
            max_takeoff_mass: Some(kg(355.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.76, -3.86, 2.01),
                kg(375.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
