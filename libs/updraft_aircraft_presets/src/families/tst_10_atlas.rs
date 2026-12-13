use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "TST-10 Atlas",
    presets: &[Preset {
        id: "tst-10-atlas",
        name: "TST-10 Atlas",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(9.85)),
            max_takeoff_mass: Some(kg(320.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.48, -3.73, 2.07),
                kg(300.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
