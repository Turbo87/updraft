use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Genesis",
    presets: &[Preset {
        id: "genesis-2",
        name: "Genesis 2",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(11.25)),
            max_takeoff_mass: Some(kg(525.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.37, -1.98, 1.25),
                kg(337.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
