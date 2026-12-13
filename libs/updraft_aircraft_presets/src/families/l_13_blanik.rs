use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "L-13 Blanik",
    presets: &[Preset {
        id: "l-13-blanik",
        name: "L-13 Blanik",
        alternative_names: &["Blanik"],
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(19.15)),
            max_takeoff_mass: Some(kg(500.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.66, -3.57, 1.99),
                kg(472.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
