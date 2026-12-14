use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Antares 20",
    presets: &[Preset {
        id: "antares-20e",
        name: "Antares 20E",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(12.6)),
            max_takeoff_mass: Some(kg(660.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.12, -2.01, 1.41),
                kg(529.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
