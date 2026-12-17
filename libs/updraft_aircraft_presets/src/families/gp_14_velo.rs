use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration, Seats};

pub(crate) const FAMILY: Family = Family {
    name: "GP 14 Velo",
    presets: &[Preset {
        id: "gp-14-se-velo",
        name: "GP 14 SE Velo",
        // No flight manual, type certificate, or manufacturer document with the number
        // of seats was available. The value comes from the AeroExpo catalog, as of
        // December 2026. The three-view drawing in the leaflet of the manufacturer,
        // April 2016, page 1, agrees with it.
        seats: Some(Seats::One { arm: None }),
        typical_empty_mass: Some(kg(175.)),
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
