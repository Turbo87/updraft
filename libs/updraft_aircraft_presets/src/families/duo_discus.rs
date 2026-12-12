use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Duo Discus",
    presets: &[Preset {
        id: "duo-discus",
        name: "Duo Discus",
        configurations: &[PresetConfiguration {
            id: "default",
            polar: Some(Polar::from_coefficients((1.75, -2.68, 1.54), kg(492.))),
            wing_area: Some(m2(16.4)),
            max_takeoff_mass: Some(kg(750.)),
            ..PresetConfiguration::EMPTY
        }],
        ..Preset::EMPTY
    }],
};
