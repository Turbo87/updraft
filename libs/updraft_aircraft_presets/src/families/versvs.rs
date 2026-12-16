use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "VersVS",
    presets: &[Preset {
        id: "versvs",
        name: "VersVS",
        // No flight manual or type certificate of the VersVS was available. It is a
        // Diana 2 with a shorter wing (soaring.eu, August 2015), and the Diana 2 is a
        // single-seater (Type certificate data sheet EASA.A.451, issue 04, April 2026,
        // page 8).
        seats: Some(Seats::One { arm: None }),
        typical_empty_mass: Some(kg(200.)),
        configurations: &[PresetConfiguration {
            id: "13-5m",
            name: Some("13.5 m"),
            wing_area: Some(m2(8.15)),
            max_takeoff_mass: Some(kg(350.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.34, -4.05, 2.32),
                kg(285.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
