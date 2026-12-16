use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "Genesis",
    presets: &[Preset {
        id: "genesis-2",
        name: "Genesis 2",
        // Flight Manual Genesis 2, revision 1, August 2000, pages 2 and 7
        seats: Some(Seats::One { arm: None }),
        typical_empty_mass: Some(kg(240.)),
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
