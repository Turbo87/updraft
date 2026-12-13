use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "VersVS",
    presets: &[Preset {
        id: "versvs",
        name: "VersVS",
        configurations: &[PresetConfiguration {
            id: "13-5m",
            name: Some("13.5 m"),
            wing_area: Some(m2(8.15)),
            max_takeoff_mass: Some(kg(350.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.34, -4.05, 2.32),
                kg(285.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
