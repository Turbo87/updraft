use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, Fuel, Polar,
    Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "19 manual": Flight Manual LAK-19, revision 7, July 2007
// - "19T manual": Flight Manual LAK-19T, September 2006, revision 1, January 2008
// - "EASA.A.012": Type certificate data sheet EASA.A.012, issue 3, October 2006
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// Each span is available with and without winglets (EASA.A.012, pages A-2 and B-2).
// The manuals give the same values for both, so the winglets have no configurations.

/// The values that all configurations share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // 19 manual, pages 4.9 (dump times), 6.7 (arms), and 6.9 (capacities), and 19T
        // manual, pages 4-12, 6-6, and 6-8
        water_tanks: Some(
            const {
                &[
                    WaterTank {
                        name: "Wing",
                        capacity: liters(180.),
                        dump_time: Some(seconds(270)),
                        arm: Some(mm(168.)),
                    },
                    WaterTank {
                        name: "Tail",
                        capacity: liters(8.),
                        dump_time: Some(seconds(90)),
                        arm: Some(mm(4003.)),
                    },
                ]
            },
        ),
        // 19 manual, page 2.4, and 19T manual, page 2-4
        min_approach_speed: Some(kmh(95.)),
        // 19 manual, page 2.3, and 19T manual, page 2-3. EASA.A.012, page A-3, gives an
        // aerotow speed of 205 km/h for the LAK-19.
        max_winch_launch_speed: Some(kmh(140.)),
        max_aerotow_speed: Some(kmh(160.)),
        max_landing_gear_speed: Some(kmh(205.)),
        // 19 manual, page 2.2, and 19T manual, page 2-2. The manuals give steps, and each
        // speed is the limit up to its altitude.
        vne: Some(Vne {
            speed: kmh(275.),
            constant_up_to: Some(meters(4000.)),
            table: const {
                &[
                    (meters(5000.), kmh(260.)),
                    (meters(6000.), kmh(245.)),
                    (meters(8000.), kmh(220.)),
                    (meters(10000.), kmh(195.)),
                ]
            },
        }),
        // 19 manual, page 3.4, and 19T manual, page 3-5. Both permit the extension up to
        // V<sub>NE</sub>. Page 2-6 of the 19T manual has load factors for this speed.
        max_airbrake_speed: Some(kmh(275.)),
        // 19 manual, page 2.5, and 19T manual, page 2-6
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(182.),
            aft: mm(305.),
        })),
        ..PresetConfiguration::with_polar(polar)
    }
}

const SPAN_15M: PresetConfiguration = PresetConfiguration {
    id: "15m",
    name: Some("15 m"),
    // 19 manual, page 1.4, and 19T manual, page 1-4
    wing_area: Some(m2(9.06)),
    // DMSt, page 4
    dmst_index: Some(108.),
    // OLC
    olc_handicap: Some(108.),
    // 19 manual, page 2.5, and 19T manual, page 2-5
    max_takeoff_mass: Some(kg(480.)),
    // 19 manual, page 5.4, and 19T manual, page 5-4. Both contain the same diagram.
    ..base(Polar::from_points(
        [
            (kmh(90.), mps(0.60)),
            (kmh(130.), mps(0.91)),
            (kmh(170.), mps(1.81)),
        ],
        kg(345.),
    ))
};

const SPAN_18M: PresetConfiguration = PresetConfiguration {
    id: "18m",
    name: Some("18 m"),
    // 19 manual, page 1.4, and 19T manual, page 1-4
    wing_area: Some(m2(9.8)),
    // DMSt, page 2
    dmst_index: Some(114.),
    // 19 manual, page 2.5, and 19T manual, page 2-5
    max_takeoff_mass: Some(kg(500.)),
    // 19 manual, page 5.4, and 19T manual, page 5-4. Both contain the same diagram.
    ..base(Polar::from_points(
        [
            (kmh(90.), mps(0.515)),
            (kmh(130.), mps(0.895)),
            (kmh(170.), mps(1.77)),
        ],
        kg(350.),
    ))
};

/// Adds the values of the LAK-19.
const fn lak_19(configuration: PresetConfiguration, weglide_id: u32) -> PresetConfiguration {
    PresetConfiguration {
        weglide_id: Some(weglide_id),
        // 19 manual, page 5.3, without water. The manual does not give the mass.
        stall_speed: Some(StallSpeed {
            speed: kmh(82.),
            mass: None,
        }),
        // 19 manual, pages 2.2 and 2.3
        vra: Some(kmh(205.)),
        va: Some(kmh(205.)),
        ..configuration
    }
}

/// Adds the values of the LAK-19T.
const fn lak_19t(configuration: PresetConfiguration, weglide_id: u32) -> PresetConfiguration {
    PresetConfiguration {
        weglide_id: Some(weglide_id),
        // 19T manual, page 5-3, without water. The manual does not give the mass. The
        // speed is valid for the extended engine, because the manual gives the speed with
        // the retracted engine only for the maximum mass (95 km/h).
        stall_speed: Some(StallSpeed {
            speed: kmh(81.),
            mass: None,
        }),
        // 19T manual, pages 2-2 and 2-3
        vra: Some(kmh(190.)),
        va: Some(kmh(190.)),
        ..configuration
    }
}

/// The loading of both variants. 19 manual, pages 6.7 and 6.8, and 19T manual, pages
/// 6-6 and 6-7.
const LOADING: Preset = Preset {
    // The arm is -520 mm with the seat at the rear and -670 mm with the seat at the
    // front. The manuals do not give an arm for a seat position between them.
    seats: Some(Seats::One { arm: None }),
    baggage_arm: Some(mm(150.)),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "LAK-19",
    presets: &[
        Preset {
            id: "lak-19",
            name: "LAK-19",
            engine: Some(Engine::None),
            // 19 manual, page 6.7. The fin battery is not in the list, because it must always
            // be in the aircraft (page 6.5). The 19T manual gives another arm for the baggage
            // battery. The arm of 520 mm fits the change of the center of gravity that page
            // 6.5 gives for a flight without this battery.
            removable_equipment: &[Equipment {
                name: "Baggage battery",
                mass: kg(2.6),
                arm: Some(mm(520.)),
            }],
            // 19 manual, page 6.7. The manual does not give the mass of one weight. It only
            // says that 1.75 kg replace 5 kg of the pilot mass (page 6.5).
            trim_ballast: Some(TrimBallast {
                name: "Nose",
                max_mass: kg(5.),
                piece_mass: None,
                arm: Some(mm(-1785.)),
            }),
            typical_empty_mass: Some(kg(240.)),
            configurations: &[
                lak_19(SPAN_15M, 457),
                PresetConfiguration {
                    // OLC
                    olc_handicap: Some(114.),
                    ..lak_19(SPAN_18M, 111)
                },
            ],
            ..LOADING
        },
        Preset {
            id: "lak-19t",
            name: "LAK-19T",
            // 19T manual, page 6-9. The value is only an example for the loading table.
            typical_empty_mass: Some(kg(273.)),
            // 19T manual, page 6-6. The aircraft can have the fin battery only with a pilot of
            // 100 to 110 kg. It then replaces one baggage battery (page 6-5). Pages 4-3 and 4-5
            // do not name this exception.
            removable_equipment: &[
                Equipment {
                    name: "Fin battery",
                    mass: kg(3.5),
                    arm: Some(mm(4192.)),
                },
                Equipment {
                    name: "Baggage battery",
                    mass: kg(2.6),
                    arm: Some(mm(157.)),
                },
            ],
            // 19T manual, pages 2-10 (masses) and 6-6 (arm)
            trim_ballast: Some(TrimBallast {
                name: "Nose",
                max_mass: kg(5.25),
                piece_mass: Some(kg(1.75)),
                arm: Some(mm(-1785.)),
            }),
            // 19T manual, page 2-5. The manual does not give the arm of the fuel tank.
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                capacity: Some(liters(7.2)),
                consumption_per_hour: Some(liters(12.)),
                arm: None,
            }),
            configurations: &[
                lak_19t(SPAN_15M, 566),
                PresetConfiguration {
                    // OLC
                    olc_handicap: Some(113.),
                    ..lak_19t(SPAN_18M, 565)
                },
            ],
            ..LOADING
        },
    ],
};
