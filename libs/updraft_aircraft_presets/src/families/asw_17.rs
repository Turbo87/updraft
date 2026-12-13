use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "ASW 17",
    presets: &[Preset {
        id: "asw-17",
        name: "ASW 17",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(14.8)),
            max_takeoff_mass: Some(kg(610.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.27, -1.94, 1.3),
                kg(444.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
