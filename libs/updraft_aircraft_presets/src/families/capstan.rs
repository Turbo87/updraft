use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "Capstan",
    presets: &[Preset {
        id: "t-49b-capstan",
        name: "T.49B Capstan",
        // No flight manual, type certificate, or manufacturer document with the number
        // of seats was available. The value comes from the FAA aircraft registry, as of
        // December 2026, entry N7475 on flightaware.com.
        seats: Some(Seats::Two {
            front_arm: None,
            rear_arm: None,
        }),
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(20.43)),
            max_takeoff_mass: Some(kg(567.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.97, -3.59, 1.71),
                kg(566.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
