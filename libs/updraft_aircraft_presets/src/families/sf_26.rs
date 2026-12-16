use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "SF 26",
    presets: &[Preset {
        id: "sf-26",
        name: "SF 26",
        // Type certificate data sheet EASA.A.103, issue 03, September 2012, pages 4 and
        // 5
        seats: Some(Seats::One { arm: None }),
        typical_empty_mass: Some(kg(190.)),
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(12.3)),
            max_takeoff_mass: Some(kg(310.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (3.03, -4.57, 2.47),
                kg(369.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
