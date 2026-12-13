use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "TST-14 Bonus",
    presets: &[Preset {
        id: "tst-14-bonus",
        name: "TST-14 Bonus",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(12.01)),
            max_takeoff_mass: Some(kg(472.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.2, -3.65, 2.26),
                kg(467.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
