use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Ka 6",
    presets: &[Preset {
        id: "ka-6e",
        name: "Ka 6E",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(12.4)),
            max_takeoff_mass: Some(kg(300.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.96, -3.03, 1.35),
                kg(270.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
