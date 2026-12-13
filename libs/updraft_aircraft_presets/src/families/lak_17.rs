use crate::units::{kg, m2};
use crate::{Family, Polar, Preset, PresetConfiguration};

pub(crate) const FAMILY: Family = Family {
    name: "LAK-17",
    presets: &[
        Preset {
            id: "lak-17",
            name: "LAK-17",
            configurations: &[
                PresetConfiguration {
                    id: "15m",
                    name: Some("15 m"),
                    wing_area: Some(m2(9.18)),
                    max_takeoff_mass: Some(kg(500.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.28, -2.21, 1.53),
                        kg(310.),
                    ))
                },
                PresetConfiguration {
                    id: "18m",
                    name: Some("18 m"),
                    wing_area: Some(m2(10.32)),
                    max_takeoff_mass: Some(kg(500.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.05, -1.42, 0.93),
                        kg(326.),
                    ))
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "lak-17b-fes",
            name: "LAK-17B FES",
            configurations: &[PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                wing_area: Some(m2(10.32)),
                max_takeoff_mass: Some(kg(600.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (0.99, -1.65, 1.25),
                    kg(490.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "lak-17c-fes",
            name: "LAK-17C FES",
            configurations: &[
                PresetConfiguration {
                    id: "15m",
                    name: Some("15 m"),
                    wing_area: Some(m2(9.18)),
                    max_takeoff_mass: Some(kg(550.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.45, -3., 2.26),
                        kg(427.),
                    ))
                },
                PresetConfiguration {
                    id: "18m",
                    name: Some("18 m"),
                    wing_area: Some(m2(10.32)),
                    max_takeoff_mass: Some(kg(600.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.08, -1.93, 1.43),
                        kg(444.),
                    ))
                },
                PresetConfiguration {
                    id: "21m",
                    name: Some("21 m"),
                    wing_area: Some(m2(11.58)),
                    max_takeoff_mass: Some(kg(600.)),
                    ..PresetConfiguration::with_polar(Polar::from_coefficients(
                        (1.23, -2.01, 1.3),
                        kg(455.),
                    ))
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "lak-17-mini-fes",
            name: "LAK-17 mini FES",
            alternative_names: &["miniLAK FES", "miniLAK"],
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(8.41)),
                max_takeoff_mass: Some(kg(350.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.83, -3.39, 2.26),
                    kg(343.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "lak-13-5m-fes",
            name: "LAK 13.5m FES",
            configurations: &[PresetConfiguration {
                id: "default",
                wing_area: Some(m2(8.41)),
                max_takeoff_mass: Some(kg(350.)),
                ..PresetConfiguration::with_polar(Polar::from_coefficients(
                    (1.33, -2.13, 1.52),
                    kg(343.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
