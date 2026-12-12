use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Puchacz",
    presets: &[Preset {
        id: "puchacz",
        name: "Puchacz",
        configurations: &[PresetConfiguration {
            id: "default",
            polar: Some(Polar::from_coefficients((2.08, -2.5, 1.42), kg(545.))),
            wing_area: Some(m2(18.16)),
            max_takeoff_mass: Some(kg(570.)),
            ..PresetConfiguration::EMPTY
        }],
        ..Preset::EMPTY
    }],
};
