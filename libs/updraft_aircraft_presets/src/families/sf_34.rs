use crate::units::{kg, m2, mm};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "SF 34",
    presets: &[Preset {
        id: "sf-34",
        name: "SF 34",
        // Flight Manual SF 34, English edition for the USA, September 1983, revision 1,
        // 1989, pages 4 and 20. The datum is 2000 mm in front of the leading edge of
        // the wing at the root rib.
        seats: Some(Seats::Tandem {
            front_arm: Some(mm(950.)),
            rear_arm: Some(mm(1980.)),
        }),
        typical_empty_mass: Some(kg(320.)),
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(14.8)),
            max_takeoff_mass: Some(kg(540.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients((1.8, -2.6, 1.65), kg(444.)))
        }],
        ..Preset::EMPTY
    }],
};
