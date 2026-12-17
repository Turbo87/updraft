use crate::units::{kg, m2, mm};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "TST-14 Bonus",
    presets: &[Preset {
        id: "tst-14-bonus",
        name: "TST-14 Bonus",
        // Aircraft Operating Instructions TST-14 Bonus M, November 2006, English
        // edition, pages 10 and 20. The datum is the nose of the fuselage.
        seats: Some(Seats::Tandem {
            front_arm: Some(mm(1370.)),
            rear_arm: Some(mm(2595.)),
        }),
        typical_empty_mass: Some(kg(290.)),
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
