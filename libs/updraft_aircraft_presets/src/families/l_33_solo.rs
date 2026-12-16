use crate::units::{kg, m2, mm};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

#[expect(clippy::approx_constant, reason = "3.14 is a polar coefficient")]
pub(crate) const FAMILY: Family = Family {
    name: "L-33 Solo",
    presets: &[Preset {
        id: "l-33-solo",
        name: "L-33 Solo",
        // Flight Manual L 33 Solo, document Do-L33.1012.3, revision 3, March 2006,
        // pages 1-3 and 6-4. The datum is levelling point No. 1, a rivet on the first
        // bulkhead (page 2-4).
        seats: Some(Seats::One {
            arm: Some(mm(996.)),
        }),
        typical_empty_mass: Some(kg(215.)),
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(11.)),
            max_takeoff_mass: Some(kg(340.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.45, -3.14, 1.75),
                kg(281.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
