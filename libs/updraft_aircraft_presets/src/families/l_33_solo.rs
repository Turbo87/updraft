use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

#[expect(clippy::approx_constant, reason = "3.14 is a polar coefficient")]
pub(crate) const FAMILY: Family = Family {
    name: "L-33 Solo",
    presets: &[Preset {
        id: "l-33-solo",
        name: "L-33 Solo",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(11.)),
            max_takeoff_mass: Some(kg(340.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.45, -3.14, 1.75),
                kg(281.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
