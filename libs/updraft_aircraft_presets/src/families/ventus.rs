use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "b manual": Flight Manual Ventus b, January 1981, with the changed pages of
//   technical note 349-7, May 1983. The available copy also contains pages of the
//   Ventus c manual for the fin tank, from modification bulletin 349-19, July
//   1987. They have no reliable page numbers, so the comments name the section.
// - "EASA.A.274": Type certificate data sheet EASA.A.274, issue 4, November 2025,
//   for the Ventus a, b, and c
// - "EASA.A.301": Type certificate data sheet EASA.A.301, issue 4, July 2023, for
//   the Ventus bT, cT, and cM
// - "LBA 825": German type certificate data sheet 825, variant Ventus cM, issue 4,
//   March 1994
// - "BGA a/b sheet": BGA glider data sheet Ventus a & b, June 2025
// - "BGA bT sheet": BGA glider data sheet Ventus bT, May 2014
// - "BGA c sheet": BGA glider data sheet Ventus c, April 2009
// - "BGA cT sheet": BGA glider data sheet Ventus cT, July 2020
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The flight manuals of the other variants were not available. The British
// Gliding Association (BGA) made its data sheets from the manuals. They contain
// some errors, so the presets use them only for the arm of the pilot (a, c, and
// cT), the decrease of the VNE with altitude (a, b, and bT with 16.6 m, c, and cT),
// and the arm of the fuel (cT).
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The Ventus c and the cT can also have a span of 16.6 m (EASA.A.274, page 26, and
// EASA.A.301, page 20). This configuration is missing, because no source gives
// its polar. The older variants with 16.6 m have a different wing. The DMSt list
// and WeGlide do not contain this configuration.
//
// All variants can have winglets with a span of 15 m (for example EASA.A.274,
// page 17). They have no configuration, because the DMSt list and WeGlide do not
// distinguish them.

/// The values that the Ventus a, b, and bT share with both spans.
///
/// The Ventus b and the bT have a longer fuselage than the Ventus a. The bT is a
/// Ventus b/16.6 with an engine (EASA.A.301, page 9). All three have the same
/// wing.
const fn a_b_bt(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // EASA.A.274, pages 6, 10, 11, 16, 20, and 21, and EASA.A.301, page 8. The limit
        // of the bT with 15 m is 500 kg without the engine and the fuel tank.
        //
        // With 15 m, the limit of the Ventus a and b is higher after the optional
        // technical note 349-7: 525 kg for the serial numbers 94 to 140 and from 142
        // with the release hook G 72 or G 73, and 500 kg for all others (EASA.A.274,
        // pages 7, 12, 17, and 23).
        max_takeoff_mass: Some(kg(430.)),
        // b manual, page 42. The other variants have the same wing.
        water_tanks: Some(
            const {
                &[WaterTank {
                    name: "Wing",
                    capacity: liters(2. * 84.),
                    dump_time: Some(seconds(4 * 60)),
                    arm: None,
                }]
            },
        ),
        // EASA.A.274, pages 10 and 20, and EASA.A.301, page 7. A Ventus a or b without
        // the optional conversion to 16.6 m has the limit 200 km/h for both speeds
        // (EASA.A.274, pages 5 and 15).
        vra: Some(kmh(190.)),
        va: Some(kmh(190.)),
        // EASA.A.274, pages 5, 10, 15, and 20, and EASA.A.301, page 7
        vne: Some(Vne {
            speed: kmh(250.),
            constant_up_to: None,
            table: &[],
        }),
        max_winch_launch_speed: Some(kmh(150.)),
        max_aerotow_speed: Some(kmh(180.)),
        flaps: Some(Flaps::Settings {
            reference_mass: None,
            settings: const {
                &[
                    flap("S", None, 250.),
                    flap("-2", None, 250.),
                    flap("-1", None, 250.),
                    flap("0", None, 160.),
                    flap("+1", None, 160.),
                    flap("+2", None, 160.),
                    flap("L", None, 160.),
                ]
            },
        }),
        // EASA.A.274, pages 6, 11, 16, and 21, and EASA.A.301, page 8
        center_of_gravity_limits: center_of_gravity_limits(200., 340.),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The Ventus a, b, and bT with 15 m. The values of the b manual are also valid
/// for the other variants, because they have the same wing.
const A_B_BT_15M: PresetConfiguration = PresetConfiguration {
    id: "15m",
    name: Some("15 m"),
    // EASA.A.274, pages 4 and 14, and EASA.A.301, page 5
    wing_area: Some(m2(9.51)),
    // OLC
    olc_handicap: Some(111.),
    // b manual, page 37, flap +2, for the wing loading of 33 kg/m². The table on page
    // 39 gives setting L only with extended airbrakes. The markings of the airspeed
    // indicator on page 17 show that the stall speed with setting L and retracted
    // airbrakes is the same as with +2.
    stall_speed: Some(StallSpeed {
        speed: kt(33.),
        mass: Some(kg(33. * 9.51)),
    }),
    // b manual, page 17
    min_approach_speed: Some(kt(54.)),
    // b manual, page 5. The manual has the same limit in knots for low altitudes.
    vne: Some(Vne {
        speed: kmh(250.),
        constant_up_to: Some(feet(15000.)),
        table: &[
            (feet(20000.), kt(133.)),
            (feet(22500.), kt(127.)),
            (feet(25000.), kt(122.)),
            (feet(27500.), kt(117.)),
            (feet(30000.), kt(111.)),
            (feet(32500.), kt(106.)),
            (feet(35000.), kt(100.)),
            (feet(37500.), kt(95.)),
            (feet(40000.), kt(90.)),
        ],
    }),
    // b manual, page 41, as 135 knots
    max_airbrake_speed: Some(kmh(250.)),
    // The maximum speeds come from the certificates, see `a_b_bt()`. The switch speeds
    // come from the table "Optimum Airspeeds in km/h" in the b manual, after page
    // 36A. The manual gives one range for +1 and +2 together.
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(310.)),
        settings: &[
            flap("S", Some(205.), 250.),
            flap("-2", Some(135.), 250.),
            flap("-1", Some(115.), 250.),
            flap("0", Some(85.), 160.),
            flap("+1", None, 160.),
            flap("+2", Some(75.), 160.),
            flap("L", None, 160.),
        ],
    }),
    // b manual, polar diagram on the last page, for the wing loading of 33 kg/m²
    ..a_b_bt(Polar::from_points(
        [
            (kmh(90.), mps(0.59)),
            (kmh(130.), mps(0.94)),
            (kmh(170.), mps(1.7)),
        ],
        kg(33. * 9.51),
    ))
};

/// The Ventus a, b, and bT with 16.6 m. The b manual does not cover this span, so
/// most values that depend on the span are missing.
const A_B_BT_16M: PresetConfiguration = PresetConfiguration {
    id: "16m",
    name: Some("16.6 m"),
    // EASA.A.274, pages 9 and 19
    wing_area: Some(m2(9.96)),
    // OLC
    olc_handicap: Some(113.),
    // BGA a/b sheet and BGA bT sheet
    vne: Some(Vne {
        speed: kmh(250.),
        constant_up_to: Some(meters(5000.)),
        table: &[
            (meters(6000.), kmh(249.)),
            (meters(7000.), kmh(235.)),
            (meters(8000.), kmh(222.)),
            (meters(9000.), kmh(209.)),
            (meters(10000.), kmh(197.)),
            (meters(12000.), kmh(171.)),
        ],
    }),
    ..a_b_bt(Polar::from_coefficients((1.29, -1.89, 1.2), kg(330.)))
};

/// EASA.A.274, pages 10 and 20. The limit of an aircraft without the optional
/// conversion to 16.6 m is 250 km/h (EASA.A.274, pages 5 and 15).
const A_B_LANDING_GEAR_SPEED: f64 = 180.;

/// The values that the Ventus c, cT, and cM share with both spans.
///
/// Their wing is different from the wing of the older variants. It has airbrakes
/// on the upper surface (EASA.A.274, pages 14 and 26).
const fn c_ct_cm(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // EASA.A.274, page 27, and EASA.A.301, pages 15, 21, and 22
        vra: Some(kmh(180.)),
        va: Some(kmh(180.)),
        vne: Some(Vne {
            speed: kmh(270.),
            constant_up_to: None,
            table: &[],
        }),
        max_winch_launch_speed: Some(kmh(150.)),
        max_aerotow_speed: Some(kmh(180.)),
        max_landing_gear_speed: Some(kmh(180.)),
        flaps: Some(Flaps::Settings {
            reference_mass: None,
            settings: const {
                &[
                    flap("-2", None, 270.),
                    flap("-1", None, 270.),
                    flap("0", None, 160.),
                    flap("+1", None, 160.),
                    flap("+2", None, 160.),
                    flap("L", None, 160.),
                ]
            },
        }),
        // The optional fin tank of the cT (EASA.A.301, page 24) and the cM (page 13) is
        // missing, because no source gives its capacity.
        water_tanks: Some(const { &[C_WING_TANK] }),
        // EASA.A.274, page 27, and EASA.A.301, page 23. The cM has another limit.
        center_of_gravity_limits: center_of_gravity_limits(200., 325.),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The Ventus c with 15 m. The cT and the cM have the same wing geometry
/// (EASA.A.301, pages 14 and 20), so they use the polar of the Ventus c.
const C_CT_CM_15M: PresetConfiguration = PresetConfiguration {
    id: "15m",
    name: Some("15 m"),
    // EASA.A.274, page 26, and EASA.A.301, pages 14 and 20
    wing_area: Some(m2(9.51)),
    // DMSt, page 3
    dmst_index: Some(110.),
    // OLC. The cM has another handicap.
    olc_handicap: Some(111.),
    ..c_ct_cm(Polar::from_coefficients((1.63, -2.68, 1.69), kg(332.)))
};

/// The Ventus c with 17.6 m. The cT and the cM have the same wing geometry
/// (EASA.A.301, pages 14 and 20), so they use the polar of the Ventus c.
const C_CT_CM_17M: PresetConfiguration = PresetConfiguration {
    id: "17m",
    name: Some("17.6 m"),
    // EASA.A.274, page 26, and EASA.A.301, pages 14 and 20
    wing_area: Some(m2(10.15)),
    // DMSt, page 2
    dmst_index: Some(115.),
    // OLC
    olc_handicap: Some(114.),
    ..c_ct_cm(Polar::from_coefficients((1.64, -2.47, 1.43), kg(336.)))
};

/// BGA c sheet and BGA cT sheet. The sheets do not give the altitude up to which
/// the speed is constant. It is calculated from their table. The table matches a
/// constant true airspeed above this altitude.
const C_CT_VNE: Vne = Vne {
    speed: kmh(270.),
    constant_up_to: Some(meters(2700.)),
    table: &[],
};

/// b manual, section 1.1, on a page of the Ventus c manual. No source gives the
/// dump time. The cT and the cM have the same wing.
const C_WING_TANK: WaterTank = WaterTank {
    name: "Wing",
    capacity: liters(168.),
    dump_time: None,
    arm: None,
};

/// b manual, sections 1.1 and 4.8, on pages of the Ventus c manual. The fin tank
/// is an option (EASA.A.274, page 28).
const C_FIN_TANK: WaterTank = WaterTank {
    name: "Tail",
    capacity: liters(5.),
    dump_time: Some(seconds(2 * 60)),
    arm: None,
};

const fn flap(name: &'static str, switch_speed: Option<f64>, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: match switch_speed {
            Some(speed) => Some(kmh(speed)),
            None => None,
        },
        max_speed: Some(kmh(max_speed)),
    }
}

const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

const fn seat(arm: f64) -> Option<Seats> {
    Some(Seats::One { arm: Some(mm(arm)) })
}

pub(crate) const FAMILY: Family = Family {
    name: "Ventus",
    presets: &[
        Preset {
            id: "ventus-a",
            name: "Ventus a",
            alternative_names: &["Ventus"],
            // BGA a/b sheet
            seats: seat(-440.),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(214.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(40),
                    // DMSt, page 3
                    dmst_index: Some(111.),
                    max_landing_gear_speed: Some(kmh(A_B_LANDING_GEAR_SPEED)),
                    ..A_B_BT_15M
                },
                PresetConfiguration {
                    weglide_id: Some(116),
                    // DMSt, page 2
                    dmst_index: Some(114.),
                    max_landing_gear_speed: Some(kmh(A_B_LANDING_GEAR_SPEED)),
                    ..A_B_BT_16M
                },
            ],
            ..Preset::EMPTY
        },
        // The b manual, page 9, also describes trim weights of 2 kg at an arm of
        // -1745 mm. They are not in the preset, because the manual does not give
        // their number.
        Preset {
            id: "ventus-b",
            name: "Ventus b",
            alternative_names: &["Ventus"],
            // b manual, page 9
            seats: seat(-518.),
            // b manual, page 10
            baggage_arm: Some(mm(845.)),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(250.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(41),
                    // DMSt, page 3
                    dmst_index: Some(110.),
                    max_landing_gear_speed: Some(kmh(A_B_LANDING_GEAR_SPEED)),
                    ..A_B_BT_15M
                },
                PresetConfiguration {
                    weglide_id: Some(117),
                    // DMSt, page 2
                    dmst_index: Some(113.),
                    max_landing_gear_speed: Some(kmh(A_B_LANDING_GEAR_SPEED)),
                    ..A_B_BT_16M
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "ventus-bt",
            name: "Ventus bT",
            alternative_names: &["Ventus"],
            // b manual, page 9. The Ventus b/16.6 can have the fuselage of the bT
            // (EASA.A.274, page 23).
            seats: seat(-518.),
            // EASA.A.301, pages 3 (no self-launch) and 5
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            // EASA.A.301, page 6. The optional aluminum tank has 16 L, with the same
            // unusable fuel.
            fuel: Some(Fuel {
                capacity: Some(liters(14. - 1.)),
                consumption_per_hour: None,
                arm: None,
            }),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(42),
                    // DMSt, page 3
                    dmst_index: Some(110.),
                    // EASA.A.301, page 7. This limit is higher than the one of the
                    // Ventus b/16.6.
                    max_landing_gear_speed: Some(kmh(250.)),
                    ..A_B_BT_15M
                },
                PresetConfiguration {
                    weglide_id: Some(118),
                    // EASA.A.301, page 5
                    wing_area: Some(m2(9.97)),
                    // DMSt, page 2
                    dmst_index: Some(113.),
                    // EASA.A.301, page 7. This limit is higher than the one of the
                    // Ventus b/16.6.
                    max_landing_gear_speed: Some(kmh(250.)),
                    ..A_B_BT_16M
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "ventus-c",
            name: "Ventus c",
            alternative_names: &["Ventus"],
            // BGA c sheet. The Ventus c can have the fuselage of the Ventus a or the
            // Ventus b (EASA.A.274, page 26). This arm is valid for the fuselage of
            // the Ventus b. The arm in the Ventus a is -440 mm (BGA a/b sheet).
            seats: seat(-518.),
            engine: Some(Engine::None),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(680),
                    // EASA.A.274, page 27
                    max_takeoff_mass: Some(kg(525.)),
                    water_tanks: Some(&[C_WING_TANK, C_FIN_TANK]),
                    vne: Some(C_CT_VNE),
                    ..C_CT_CM_15M
                },
                PresetConfiguration {
                    weglide_id: Some(103),
                    // EASA.A.274, page 27
                    max_takeoff_mass: Some(kg(500.)),
                    water_tanks: Some(&[C_WING_TANK, C_FIN_TANK]),
                    vne: Some(C_CT_VNE),
                    ..C_CT_CM_17M
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "ventus-ct",
            name: "Ventus cT",
            alternative_names: &["Ventus"],
            // BGA cT sheet
            seats: seat(-518.),
            // EASA.A.301, pages 18 (no self-launch) and 20
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // EASA.A.301, page 21, for the upper tank. The optional lower tank has
                // 15 L. The unusable fuel is 1.5 L with both tanks.
                capacity: Some(liters(16. - 1.)),
                consumption_per_hour: None,
                // BGA cT sheet
                arm: Some(mm(300.)),
            }),
            // EASA.A.301, page 22 (maximum mass). The limit is 500 kg without the engine
            // and the fuel tank. With 17.6 m, it stays 430 kg for the serial numbers
            // 66, 70 to 82, 86, and 108 (page 25).
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(44),
                    max_takeoff_mass: Some(kg(430.)),
                    vne: Some(C_CT_VNE),
                    ..C_CT_CM_15M
                },
                PresetConfiguration {
                    weglide_id: Some(105),
                    max_takeoff_mass: Some(kg(430.)),
                    vne: Some(C_CT_VNE),
                    ..C_CT_CM_17M
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "ventus-cm",
            name: "Ventus cM",
            alternative_names: &["Ventus"],
            // EASA.A.301, page 16. No source gives the arm.
            seats: Some(Seats::One { arm: None }),
            // LBA 825, page 2 (self-launch), and EASA.A.301, page 14
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            // EASA.A.301, page 14, for the two tanks in the fuselage (12.5 L and 15 L). An
            // optional tank in the wing has 15.5 L. The lower tank has 13.5 L with the
            // optional larger wheel.
            fuel: Some(Fuel {
                capacity: Some(liters(12.5 + 15. - 1.5)),
                consumption_per_hour: None,
                arm: None,
            }),
            configurations: &[
                // The span of 15 m is permitted only without the engine (EASA.A.301, page
                // 14). No source gives the decrease of the VNE of the cM with altitude.
                PresetConfiguration {
                    weglide_id: Some(43),
                    // OLC
                    olc_handicap: Some(110.),
                    // EASA.A.301, page 16, without the engine
                    max_takeoff_mass: Some(kg(500.)),
                    // EASA.A.301, page 16
                    center_of_gravity_limits: center_of_gravity_limits(215., 325.),
                    ..C_CT_CM_15M
                },
                PresetConfiguration {
                    weglide_id: Some(104),
                    // EASA.A.301, page 16. The limit is 500 kg without the engine.
                    max_takeoff_mass: Some(kg(430.)),
                    // EASA.A.301, page 16
                    center_of_gravity_limits: center_of_gravity_limits(215., 325.),
                    ..C_CT_CM_17M
                },
            ],
            ..Preset::EMPTY
        },
    ],
};
