use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Piccolo",
    presets: &[Preset {
        id: "piccolo-b",
        name: "Piccolo B",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(10.6)),
            max_takeoff_mass: Some(kg(297.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (5.57, -7.4, 3.37),
                kg(297.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
