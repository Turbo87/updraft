use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "AC-4 Russia",
    presets: &[Preset {
        id: "ac-4c-russia",
        name: "AC-4C Russia",
        alternative_names: &["AC-4", "AC-4C"],
        // EASA specific airworthiness specification EASA.SAS.A.099, issue 01, April
        // 2008, pages 2 and 4. The arms of the pilot on page 4 belong to the Me7.
        seats: Some(Seats::One { arm: None }),
        typical_empty_mass: Some(kg(140.)),
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(7.7)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.07, -2.98, 1.73),
                kg(254.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
