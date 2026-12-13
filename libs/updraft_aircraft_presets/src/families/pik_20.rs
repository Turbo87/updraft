use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "PIK-20",
    presets: &[Preset {
        id: "pik-20e",
        name: "PIK-20E",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(10.)),
            max_takeoff_mass: Some(kg(470.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.63, -2.98, 2.05),
                kg(400.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
