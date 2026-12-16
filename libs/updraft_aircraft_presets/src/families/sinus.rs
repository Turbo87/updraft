use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "Sinus",
    presets: &[Preset {
        id: "sinus",
        name: "Sinus",
        // DULV data sheets 573/04-05 1 (Sinus 912) and 573/04-05 2 (Sinus 503), April
        // 2005, with changes up to November 2015, page 2 of each
        seats: Some(Seats::Two {
            front_arm: None,
            rear_arm: None,
        }),
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(12.26)),
            max_takeoff_mass: Some(kg(450.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.48, -3.85, 2.38),
                kg(450.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
