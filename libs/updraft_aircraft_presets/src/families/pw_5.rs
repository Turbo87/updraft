use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "PW-5",
    presets: &[Preset {
        id: "pw-5-smyk",
        name: "PW-5 Smyk",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(10.2)),
            max_takeoff_mass: Some(kg(300.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.51, -3.22, 1.68),
                kg(296.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
