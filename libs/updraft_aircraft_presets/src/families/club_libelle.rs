use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "Club Libelle",
    presets: &[Preset {
        id: "h-205-club-libelle",
        name: "H 205 Club Libelle",
        alternative_names: &["Libelle Club", "H 205 Libelle"],
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(9.8)),
            max_takeoff_mass: Some(kg(350.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (1.78, -2.13, 1.2),
                kg(294.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
