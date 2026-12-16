use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "Manual": Flight and Service Manual Hornet, October 1975, English edition
// - "TM 206-20": Technical note 206-20 of Glasfaser-Flugzeug-Service,
//   October 2002, about the winglets
// - "EASA.A.241": Type certificate data sheet EASA.A.241, issue 06,
//   October 2025
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-12, which has no page numbers

/// The values that the standard tips and the winglets share.
///
/// TM 206-20 adds only instructions for the installation of the winglets to the
/// manual, so the values of the manual are also valid with winglets. EASA.A.241,
/// pages 49 to 51, gives the same limits for both.
///
/// The serial numbers 1, 2, and 89 have lower limits (EASA.A.241, page 51).
const HORNET: PresetConfiguration = PresetConfiguration {
    // Manual, page 7
    wing_area: Some(m2(9.8)),
    // Manual, page 13
    max_takeoff_mass: Some(kg(420.)),
    // Manual, page 31 (capacity) and page 32 (dump time)
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(100.),
        dump_time: Some(seconds(120)),
        arm: None,
    }]),
    // Manual, page 30
    stall_speed: Some(StallSpeed {
        speed: kmh(70.),
        mass: Some(kg(350.)),
    }),
    // EASA.A.241, page 49
    vra: Some(kmh(150.)),
    // Manual, page 10
    va: Some(kmh(150.)),
    max_winch_launch_speed: Some(kmh(150.)),
    max_aerotow_speed: Some(kmh(135.)),
    vne: Some(Vne {
        speed: kmh(250.),
        constant_up_to: Some(meters(4000.)),
        table: &[
            (meters(5000.), kmh(240.)),
            (meters(6000.), kmh(226.)),
            (meters(7000.), kmh(214.)),
            (meters(8000.), kmh(202.)),
            (meters(9000.), kmh(191.)),
            (meters(10000.), kmh(179.)),
            (meters(12000.), kmh(159.)),
        ],
    }),
    // Manual, page 31
    max_airbrake_speed: Some(kmh(250.)),
    flaps: Some(Flaps::None),
    // Manual, page 13
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(250.),
        aft: mm(375.),
    })),
    // Manual, page 52
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.0), mps(0.660)),
            (kmh(130.8), mps(1.159)),
            (kmh(173.5), mps(2.251)),
        ],
        kg(350.),
    ))
};

pub(crate) const FAMILY: Family = Family {
    name: "Hornet",
    presets: &[
        Preset {
            id: "hornet",
            name: "Hornet",
            alternative_names: &["Glasflügel Hornet"],
            // EASA.A.241, page 49
            seats: Some(Seats::One { arm: None }),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(227.)),
            configurations: &[
                PresetConfiguration {
                    id: "default",
                    name: Some("Standard tips"),
                    weglide_id: Some(269),
                    // DMSt, page 5
                    dmst_index: Some(100.),
                    // OLC
                    olc_handicap: Some(100.),
                    ..HORNET
                },
                PresetConfiguration {
                    id: "winglets",
                    name: Some("Winglets"),
                    weglide_id: Some(261),
                    // DMSt, page 5
                    dmst_index: Some(101.),
                    // OLC
                    olc_handicap: Some(101.),
                    ..HORNET
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "hornet-c",
            name: "Hornet C",
            alternative_names: &["Glasflügel Hornet C"],
            // EASA.A.241, pages 52 and 53
            seats: Some(Seats::One { arm: None }),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(227.)),
            configurations: &[PresetConfiguration {
                id: "default",
                weglide_id: Some(617),
                // DMSt, page 5
                dmst_index: Some(100.),
                // EASA.A.241, page 53
                max_takeoff_mass: Some(kg(450.)),
                vra: Some(kmh(150.)),
                va: Some(kmh(150.)),
                vne: Some(Vne {
                    speed: kmh(250.),
                    constant_up_to: None,
                    table: &[],
                }),
                max_winch_launch_speed: Some(kmh(150.)),
                max_aerotow_speed: Some(kmh(150.)),
                flaps: Some(Flaps::None),
                // EASA.A.241, page 54
                center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                    CenterOfGravityRange {
                        forward: mm(250.),
                        aft: mm(375.),
                    },
                )),
                // The manual was not available. The wing has the same geometry as the
                // wing of the Hornet.
                ..PresetConfiguration::with_polar(HORNET.polar)
            }],
            ..Preset::EMPTY
        },
    ],
};
