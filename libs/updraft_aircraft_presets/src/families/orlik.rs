use crate::units::{kg, m2, mm};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "Orlik",
    presets: &[
        Preset {
            id: "vt-16-orlik",
            name: "VT-16 Orlik",
            // Flight and Maintenance Manual VT-16 and VT-116, January 1994, Czech
            // edition, page 7, and weighing report in appendix 1. The datum is the
            // leading edge of the mean aerodynamic chord. It is 70 mm behind the
            // leading edge of the root rib, which is the datum of the German type
            // certificate data sheet 417.
            seats: Some(Seats::One {
                arm: Some(mm(-500.)),
            }),
            typical_empty_mass: Some(kg(245.)),
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(12.8)),
                max_takeoff_mass: Some(kg(345.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (3.01, -4.11, 2.13),
                    kg(335.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "vt-16-orlik-ii",
            name: "VT-16 Orlik II",
            // Flight and Maintenance Manual VT-16 and VT-116, January 1994, Czech
            // edition, page 7. The available copy has only the weighing report of the
            // VT-16, and the VT-116 has another one (page 17).
            seats: Some(Seats::One { arm: None }),
            typical_empty_mass: Some(kg(245.)),
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(12.8)),
                max_takeoff_mass: Some(kg(345.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (2.51, -3.11, 1.61),
                    kg(335.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
