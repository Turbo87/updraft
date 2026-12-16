use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "Phoenix",
    presets: &[Preset {
        id: "phoenix-u-15",
        name: "Phoenix U-15",
        // Aircraft Operating Instructions Phoenix S-LSA Glider 02/U15, July 2010, page
        // 10
        seats: Some(Seats::Two {
            front_arm: None,
            rear_arm: None,
        }),
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(12.36)),
            max_takeoff_mass: Some(kg(600.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.99, -4.77, 2.66),
                kg(420.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
