use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

#[expect(clippy::approx_constant, reason = "3.14 is a polar coefficient")]
pub(crate) const FAMILY: Family = Family {
    name: "L-23 Super Blanik",
    presets: &[Preset {
        id: "l-23-super-blanik",
        name: "L-23 Super Blanik",
        configurations: &[PresetConfiguration {
            id: "default",
            wing_area: Some(m2(19.2)),
            max_takeoff_mass: Some(kg(530.)),
            ..PresetConfiguration::with_polar(Polar::from_coefficients(
                (2.45, -3.14, 1.75),
                kg(491.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
