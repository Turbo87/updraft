use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "SF 26",
    presets: &[Preset {
        id: "sf-26",
        name: "SF 26",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(12.3)),
            max_takeoff_mass: Some(kg(310.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (3.03, -4.57, 2.47),
                kg(369.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
