use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Standard Libelle",
    presets: &[Preset {
        id: "standard-libelle",
        name: "Standard Libelle",
        configurations: &[PresetConfiguration {
            id: "default",
            polar: Some(Polar::from_coefficients((2.14, -3., 1.7), kg(294.))),
            wing_area: Some(m2(9.8)),
            max_takeoff_mass: Some(kg(350.)),
            ..PresetConfiguration::EMPTY
        }],
        ..Preset::EMPTY
    }],
};
