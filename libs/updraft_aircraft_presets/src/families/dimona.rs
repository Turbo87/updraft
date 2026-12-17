use crate::units::{kg, m2, mm};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "Dimona",
    presets: &[Preset {
        id: "dimona",
        name: "Dimona",
        // Flight Manual H 36 Dimona, November 1985, English edition for the USA, pages
        // 1-4 and 6-3. The datum is the leading edge of the wing at the root rib (page
        // 6-2).
        seats: Some(Seats::SideBySide {
            arm: Some(mm(143.)),
        }),
        typical_empty_mass: Some(kg(497.)),
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(15.24)),
            max_takeoff_mass: Some(kg(740.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.41, -3.7, 2.58),
                kg(457.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
