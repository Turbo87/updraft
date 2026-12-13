use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Stemme S10",
    presets: &[Preset {
        id: "stemme-s10-vt",
        name: "Stemme S10-VT",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(18.7)),
            max_takeoff_mass: Some(kg(850.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.41, -2.25, 1.4),
                kg(711.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
