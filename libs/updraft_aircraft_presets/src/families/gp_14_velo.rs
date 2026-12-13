use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "GP 14 Velo",
    presets: &[Preset {
        id: "gp-14-se-velo",
        name: "GP 14 SE Velo",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(7.)),
            max_takeoff_mass: Some(kg(425.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.24, -1.51, 0.92),
                kg(245.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
