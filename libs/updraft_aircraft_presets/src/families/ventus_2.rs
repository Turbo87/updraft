use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
    WaterTank,
};

// Sources:
//
// - "2a/2b manual": Flight Manual Ventus-2a and Ventus-2b, August 1995, without
//   revisions. The changed pages for the 2ax and the 2bx were not available.
// - "2a/2b maintenance manual": Maintenance Manual Ventus-2a and Ventus-2b,
//   August 1995, without revisions
// - "2cx manual": Flight Manual Ventus-2c(x), November 2003, revision 2, May 2006
// - "2cxa manual": Flight Manual Ventus-2c(x), November 2003, revision 6,
//   February 2009, French translation. Revision 6 adds the smaller fuselage.
// - "2cxM manual": Flight Manual Ventus-2cM, November 2003, without revisions
// - "2c web page": Ventus-2c/cT, Schempp-Hirth, page 1, archived on 2000-11-10,
//   and page 2, archived on 2002-11-05
// - "2cM web page": Ventus-2cM, Schempp-Hirth, page 2, archived on 2002-03-06
// - "Battery manual": FES Battery Pack GEN2 14S 40Ah, User Manual, version 1.27,
//   September 2021
// - "EASA.A.274": Type certificate data sheet EASA.A.274, issue 04, November 2025
// - "EASA.A.301": Type certificate data sheet EASA.A.301, issue 04, July 2023
// - "2bx web page": Ventus-2ax/2bx, Schempp-Hirth, archived on 2003-01-09
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The 2cx manual and the 2cxa manual have the same page numbers. A page number
// without the name of a manual is valid for both.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// There are two generations of the 2c, 2cT, and 2cM. The newer one has other
// outer wings for 18 m, another horizontal tail, and higher limits. Its sales
// names contain an "x". The certificates do not give it a name of its own
// (EASA.A.274, pages 40 and 44, and EASA.A.301, pages 26, 34, 35, and 42).
//
// No manual of the 2c, the 2cT, and the 2cM was available. They have the same
// wing. The 2cT is the 2c with an engine (2c web page, page 2), and the 2cM has
// the airframe of the 2c with a stronger fuselage (2cM web page).
//
// No manual of the 2cxT, the 2cxaT, and the 2cxa FES was available. The 2cxT has
// the wing and the length of the fuselage of the 2cx (2cx manual, page 1.4.3, and
// EASA.A.301, page 37). The other two have the wing and the length of the
// fuselage of the 2cxa (2cxa manual, page 1.4.3, and EASA.A.301, pages 37 and
// 45). The values of these parts come from the 2cx manual and the 2cxa manual.
//
// The 2cxa FES has no configuration for 15 m, because EASA.A.301, page 45,
// permits only 18 m.

/// The polar for 15 m.
///
/// No manual gives a polar for 15 m. All variants have the same wing area and
/// aspect ratio at this span (2a/2b manual, 2cx manual, and 2cxM manual, page
/// 1.4.3, and 2c web page), so all of them use the same polar.
const POLAR_15M: Polar = Polar::from_coefficients((1.28, -2.21, 1.53), kg(338.));

/// The polar for 18 m with the outer wings of the 2c, 2cT, and 2cM. The polar is
/// the one of the 2cM. The manuals of these variants were not available.
const POLAR_18M: Polar = Polar::from_coefficients((0.99, -1.42, 0.98), kg(430.));

/// The polar for 18 m with the outer wings of the newer variants. 2cx manual,
/// page 5.3.2.2, for the lower mass.
const POLAR_18M_X: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.5)),
        (kmh(130.), mps(0.87)),
        (kmh(170.), mps(1.67)),
    ],
    kg(400.),
);

/// The speeds that all variants except the 2cxa FES share.
///
/// 2a/2b manual, 2cx manual, and 2cxa manual, page 2.2, 2cxM manual, page 2.2.1,
/// EASA.A.274, pages 37 and 42, for the 2bx and the 2c, and EASA.A.301, pages 30
/// and 39, for the 2cM and the variants with a turbo.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        max_winch_launch_speed: Some(kmh(150.)),
        max_aerotow_speed: Some(kmh(180.)),
        max_landing_gear_speed: Some(kmh(180.)),
        ..PresetConfiguration::with_polar(polar)
    }
}

const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

/// The stall speed for flap +2 with retracted airbrakes and the center of gravity
/// at the front.
///
/// Without the engine running, the manuals give the speed for flap L only with
/// extended airbrakes. They also permit flap +1 for the landing (2cx manual, page
/// 4.5.4.1), but give no stall speed for it. Flap +2 is between these two
/// settings. The speeds with the center of gravity at the rear are often lower,
/// because the airspeed indication oscillates there.
const fn stall_speed(speed: f64, mass: f64) -> Option<StallSpeed> {
    Some(StallSpeed {
        speed: kmh(speed),
        mass: Some(kg(mass)),
    })
}

/// The stall speed for 15 m. 2cx manual, 2cxa manual, and 2cxM manual, page
/// 5.2.2. It is also valid for the 2c, 2cT, and 2cM, because the newer variants
/// have other outer wings only for 18 m.
const STALL_SPEED_15M: Option<StallSpeed> = stall_speed(66., 400.);

/// The flap settings S1, S, -2, -1, 0, +1, +2, and L.
///
/// `switch_speeds` contains the speeds of S1, S, -2, -1, 0, and +2. The manuals
/// give one common range for +1 and +2, so its lower end is the switch speed of
/// +2. The manuals for the 2cx, 2cxa, and 2cxM recommend +1 for turbulent
/// thermals.
const fn flap_settings(
    switch_speeds: [Option<f64>; 6],
    landing: Option<f64>,
    max_speeds: (f64, f64),
) -> [FlapSetting; 8] {
    const fn setting(name: &'static str, switch_speed: Option<f64>, max_speed: f64) -> FlapSetting {
        FlapSetting {
            name,
            switch_speed: match switch_speed {
                Some(speed) => Some(kmh(speed)),
                None => None,
            },
            max_speed: Some(kmh(max_speed)),
        }
    }

    let [s1, s, minus_2, minus_1, neutral, plus_2] = switch_speeds;
    let (negative, positive) = max_speeds;
    [
        setting("S1", s1, negative),
        setting("S", s, negative),
        setting("-2", minus_2, negative),
        setting("-1", minus_1, negative),
        setting("0", neutral, positive),
        setting("+1", None, positive),
        setting("+2", plus_2, positive),
        setting("L", landing, positive),
    ]
}

/// The highest speeds for the negative and the positive flap settings of the 2a,
/// 2b, 2bx, 2c, 2cT, and 2cM. 2a/2b manual, page 2.2, EASA.A.274, pages 37 and
/// 42, and EASA.A.301, pages 30 and 39.
const MAX_FLAP_SPEEDS: (f64, f64) = (270., 160.);

/// The same speeds for the newer variants. Page 2.2, 2cxM manual, page 2.2.1, and
/// EASA.A.301, pages 40 and 47.
const MAX_FLAP_SPEEDS_X: (f64, f64) = (285., 200.);

/// The switch speeds for 15 m at 380 kg. 2cx manual, page 4.5.3.3. The 2cxa manual
/// gives the same speeds for 400 kg, but it repeats the masses for 18 m there.
const SWITCH_SPEEDS_15M: [Option<f64>; 6] = [
    Some(215.),
    Some(172.),
    Some(145.),
    Some(113.),
    Some(102.),
    Some(75.),
];

/// The 2a, 2b, and 2bx. The page numbers are valid for the 2a/2b manual.
const TWO_PIECE_WING: PresetConfiguration = PresetConfiguration {
    id: "default",
    // Page 1.4.3
    wing_area: Some(m2(9.67)),
    // Page 2.6, and EASA.A.274, page 38, for the 2bx
    max_takeoff_mass: Some(kg(525.)),
    // Page 5.2.2. The manual gives 55 km/h for 525 kg with the center of gravity at
    // the rear.
    stall_speed: stall_speed(63., 334.),
    // Page 2.2, and EASA.A.274, page 37, for the 2bx
    vra: Some(kmh(180.)),
    va: Some(kmh(180.)),
    // Page 4.5.7.1
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: Some(meters(2000.)),
        table: &[
            (meters(3000.), kmh(260.)),
            (meters(4000.), kmh(247.)),
            (meters(5000.), kmh(234.)),
            (meters(6000.), kmh(221.)),
            (meters(7000.), kmh(209.)),
            (meters(8000.), kmh(197.)),
            (meters(9000.), kmh(186.)),
            (meters(10000.), kmh(175.)),
            (meters(12000.), kmh(151.)),
        ],
    }),
    // Page 4.5.3.2
    max_airbrake_speed: Some(kmh(270.)),
    // Page 4.5.3.3
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(330.)),
        settings: &flap_settings(
            [
                Some(185.),
                Some(170.),
                Some(125.),
                Some(100.),
                Some(90.),
                Some(65.),
            ],
            Some(60.),
            MAX_FLAP_SPEEDS,
        ),
    }),
    // Page 2.7, and EASA.A.274, page 38, for the 2bx
    center_of_gravity_limits: center_of_gravity_limits(220., 360.),
    ..base(POLAR_15M)
};

/// Page 4.5.6.1 (capacity and the upper end of the range from 4 to 5 minutes) and
/// page 6.2.5 (arm) of the 2a/2b manual.
const TWO_PIECE_WING_TANK: WaterTank = WaterTank {
    name: "Wing",
    capacity: liters(2. * 100.),
    dump_time: Some(seconds(300)),
    arm: Some(mm(179.)),
};

/// Page 4.5.6.3 (capacity), page 4.5.6.4 (dump time), and page 6.2.7 (arm) of the
/// 2a/2b manual. This tank is an option.
const fn small_tail_tank(arm: f64) -> WaterTank {
    WaterTank {
        name: "Tail",
        capacity: liters(6.5),
        dump_time: Some(seconds(90)),
        arm: Some(mm(arm)),
    }
}

const fn span_15m(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "15m",
        name: Some("15 m"),
        // Page 1.4.3, 2cxM manual, page 1.4.3, and 2c web page
        wing_area: Some(m2(9.67)),
        // DMSt, page 3. The DMSt list, the OLC list, and WeGlide have no entries for
        // the 2cx, 2cxT, and 2cxM with 15 m. These variants use the entries of the
        // 2c, 2cT, and 2cM, which are their names in the certificates.
        dmst_index: Some(114.),
        // OLC. The 2cxa also uses the entry of the 2c, because the list has the 2cxa
        // with 15 m only with an engine.
        olc_handicap: Some(114.),
        // Page 2.6, 2cxM manual, page 2.6, EASA.A.274, page 43, and EASA.A.301,
        // pages 31 and 40
        max_takeoff_mass: Some(kg(525.)),
        stall_speed: STALL_SPEED_15M,
        ..configuration
    }
}

const fn span_18m(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "18m",
        name: Some("18 m"),
        // DMSt, page 2
        dmst_index: Some(120.),
        // OLC
        olc_handicap: Some(119.),
        ..configuration
    }
}

/// The values that the 2c, 2cT, and 2cM share. EASA.A.274, page 42, and
/// EASA.A.301, pages 30 and 39.
///
/// No source gives V<sub>NE</sub> by altitude, the airbrake speed, the approach
/// speed, or the water tanks. The tanks are only in the inner wings and, as an
/// option, in the fin (EASA.A.274, page 41).
const fn first_generation(polar: Polar, flaps: Flaps) -> PresetConfiguration {
    PresetConfiguration {
        vra: Some(kmh(180.)),
        va: Some(kmh(180.)),
        vne: Some(Vne {
            speed: kmh(270.),
            constant_up_to: None,
            table: &[],
        }),
        flaps: Some(flaps),
        // EASA.A.274, page 43, and EASA.A.301, page 31 for the 2cM without the engine
        // and page 41 for the 2cT
        center_of_gravity_limits: center_of_gravity_limits(250., 380.),
        ..base(polar)
    }
}

const FIRST_GENERATION_15M: PresetConfiguration = span_15m(first_generation(
    POLAR_15M,
    // The switch speeds come from the 2cx manual, because the newer variants have
    // other outer wings only for 18 m.
    Flaps::Settings {
        reference_mass: Some(kg(380.)),
        settings: &flap_settings(SWITCH_SPEEDS_15M, None, MAX_FLAP_SPEEDS),
    },
));

const FIRST_GENERATION_18M: PresetConfiguration = PresetConfiguration {
    // 2c web page and EASA.A.301, pages 28 and 37. EASA.A.274, page 42, gives
    // 11.04 m² for the 2c.
    wing_area: Some(m2(11.)),
    // 2c web page, EASA.A.274, page 43, and EASA.A.301, pages 31 and 40. The limit
    // is 500 kg for serial numbers 1 to 7 of the 2c and the 2cT and 1 and 2 of the
    // 2cM, and for aircraft without technical note 349-21 or 825-19 (EASA.A.274,
    // page 44, and EASA.A.301, pages 34 and 42).
    max_takeoff_mass: Some(kg(525.)),
    ..span_18m(first_generation(
        POLAR_18M,
        Flaps::Settings {
            reference_mass: None,
            settings: &flap_settings([None; 6], None, MAX_FLAP_SPEEDS),
        },
    ))
};

/// The values that all newer variants share.
const fn second_generation(polar: Polar, flaps: Flaps) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2.2, 2cxM manual, page 2.2.1, and EASA.A.301, pages 40 and 47
        vra: Some(kmh(200.)),
        va: Some(kmh(200.)),
        // Page 4.5.7.1, also of the 2cxM manual
        vne: Some(Vne {
            speed: kmh(285.),
            constant_up_to: Some(meters(2000.)),
            table: const {
                &[
                    (meters(3000.), kmh(266.)),
                    (meters(4000.), kmh(253.)),
                    (meters(5000.), kmh(240.)),
                    (meters(6000.), kmh(227.)),
                    (meters(7000.), kmh(215.)),
                    (meters(8000.), kmh(203.)),
                    (meters(9000.), kmh(191.)),
                    (meters(10000.), kmh(180.)),
                ]
            },
        }),
        // Page 4.5.3.2, also of the 2cxM manual
        max_airbrake_speed: Some(kmh(285.)),
        flaps: Some(flaps),
        // Page 2.7, also of the 2cxM manual for the flight without the engine, and
        // EASA.A.301, pages 41 and 47
        center_of_gravity_limits: center_of_gravity_limits(260., 380.),
        ..base(polar)
    }
}

const SECOND_GENERATION_15M: PresetConfiguration = PresetConfiguration {
    water_tanks: Some(&[WING, TAIL]),
    ..span_15m(second_generation(
        POLAR_15M,
        Flaps::Settings {
            reference_mass: Some(kg(380.)),
            settings: &flap_settings(SWITCH_SPEEDS_15M, None, MAX_FLAP_SPEEDS_X),
        },
    ))
};

const fn second_generation_18m(polar: Polar, flaps: Flaps) -> PresetConfiguration {
    PresetConfiguration {
        // Page 1.4.3, also of the 2cxM manual. EASA.A.301, pages 37 and 45, rounds
        // it to 11.0 m².
        wing_area: Some(m2(11.03)),
        // Page 2.6, and EASA.A.301, pages 31, 40, and 47. The limit is 565 kg
        // without technical note 349-32 (2cx), 825-37 (2cxT), or 825-37/2 (2cxM), see
        // EASA.A.274, page 45, and EASA.A.301, pages 34 and 42. The 2cxM manual is
        // older than its technical note and gives 565 kg. The limit is also 565 kg
        // with the optional rescue system (2cxa manual, page 0.1.2).
        max_takeoff_mass: Some(kg(600.)),
        water_tanks: Some(const { &[WING, TIPS, TAIL] }),
        ..span_18m(second_generation(polar, flaps))
    }
}

const SECOND_GENERATION_18M: PresetConfiguration = PresetConfiguration {
    // 2cx manual, page 5.2.2, the upper end of the range from 74 to 80 km/h. The
    // translated 2cxa manual gives a range from 72 to 82 km/h on the same page.
    stall_speed: stall_speed(80., 600.),
    ..second_generation_18m(
        POLAR_18M_X,
        // Page 4.5.3.3
        Flaps::Settings {
            reference_mass: Some(kg(400.)),
            settings: &flap_settings(
                [
                    Some(186.),
                    Some(173.),
                    Some(140.),
                    Some(98.),
                    Some(86.),
                    Some(76.),
                ],
                None,
                MAX_FLAP_SPEEDS_X,
            ),
        },
    )
};

// Page 4.5.6.1 (capacities and dump time of the wing tanks), page 4.5.6.3
// (capacity of the tail tank), page 4.5.6.4 (dump time of the tail tank), page
// 6.2.5 (arms of the wing tanks), and page 6.2.7 (arm of the tail tank). The 2cxM
// manual has the same values on the same pages.
//
// The manuals give one dump time for all wing tanks.
const WING: WaterTank = WaterTank {
    name: "Wing",
    capacity: liters(2. * 87.),
    dump_time: Some(seconds(225)),
    arm: Some(mm(179.)),
};

/// The tanks in the outer wings for 18 m. The outer wings for 15 m have none.
const TIPS: WaterTank = WaterTank {
    name: "Tips",
    capacity: liters(2. * 14.),
    dump_time: Some(seconds(225)),
    arm: Some(mm(220.)),
};

/// This tank is an option.
const TAIL: WaterTank = WaterTank {
    name: "Tail",
    capacity: liters(7.8),
    dump_time: Some(seconds(90)),
    arm: Some(mm(4275.)),
};

/// Adds the values that the 2cx and the 2cxa share.
const fn second_generation_glider(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        // 2cx manual, page 2.3. The speed is 110 km/h with the optional rescue
        // system (2cxa manual, page 2.3).
        min_approach_speed: Some(kmh(105.)),
        ..configuration
    }
}

/// Adds the DMSt index for the fuselage of the 2cxa. DMSt, page 2 (18 m) and page
/// 3 (15 m).
const fn small_fuselage(
    configuration: PresetConfiguration,
    weglide_id: u32,
    dmst_index: f64,
) -> PresetConfiguration {
    PresetConfiguration {
        weglide_id: Some(weglide_id),
        dmst_index: Some(dmst_index),
        ..configuration
    }
}

/// The 2cxa, 2cxaT, and 2cxa FES with 18 m.
const SMALL_FUSELAGE_18M: PresetConfiguration = PresetConfiguration {
    // OLC. The list has no entry for the 2cxaT, so this is the one for the 2cxa.
    olc_handicap: Some(120.),
    ..SECOND_GENERATION_18M
};

/// The 2cxM. The page numbers are valid for the 2cxM manual.
const fn self_launch(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2.3
        min_approach_speed: Some(kmh(110.)),
        ..configuration
    }
}

/// Adds the center of gravity limits for the flight with an engine in the
/// fuselage. 2cxM manual, page 2.7, and EASA.A.301, page 31.
const fn with_engine(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        center_of_gravity_limits: center_of_gravity_limits(290., 380.),
        ..configuration
    }
}

/// The loading of the 2a, 2b, 2cx, 2cxa, 2cxT, 2cxaT, and 2cxM. The holder takes
/// three weights.
const fn trim_ballast(piece_mass: f64, arm: f64) -> Option<TrimBallast> {
    Some(TrimBallast {
        name: "Nose",
        max_mass: kg(3. * piece_mass),
        piece_mass: Some(kg(piece_mass)),
        arm: Some(mm(arm)),
    })
}

/// Page 6.2.2 of the 2cx manual and the 2cxM manual. In the 2cxM, the weights
/// replace the battery in the nose.
const LARGE_FUSELAGE_BALLAST: Option<TrimBallast> = trim_ballast(2.2, -1740.);

/// 2cxa manual, page 6.2.2
const SMALL_FUSELAGE_BALLAST: Option<TrimBallast> = trim_ballast(2.2, -1675.);

/// The seat of the variants without a source for the arm.
const SEAT: Option<Seats> = Some(Seats::One { arm: None });

const GLIDER: Preset = Preset {
    seats: SEAT,
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

/// The 2cT, 2cxT, and 2cxaT. EASA.A.301, page 38.
const TURBO: Preset = Preset {
    seats: SEAT,
    engine: Some(Engine::Sustainer(Drive::Petrol)),
    ..Preset::EMPTY
};

const fn turbo_fuel(capacity: f64) -> Option<Fuel> {
    Some(Fuel {
        capacity: Some(liters(capacity)),
        consumption_per_hour: None,
        arm: None,
    })
}

/// The 2cM and the 2cxM.
///
/// Both have the same fuselage tank and the engine SOLO 2625-01. Some 2cM have a
/// SOLO 2489 (EASA.A.301, pages 28 and 29), and the consumption is not valid for
/// it. Two wing tanks with 13.5 L of usable fuel each are an option.
const SELF_LAUNCH: Preset = Preset {
    seats: SEAT,
    engine: Some(Engine::SelfLaunch(Drive::Petrol)),
    fuel: Some(Fuel {
        // 2cxM manual, page 2.4: total minus unusable fuel
        capacity: Some(liters(12.5 - 0.5)),
        // 2cxM manual, page 5.3.2.3, in level flight. It is 21.5 L/h in a climb.
        consumption_per_hour: Some(liters(17.)),
        arm: None,
    }),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "Ventus 2",
    presets: &[
        // The 2ax has another tail and Maughmer winglets. The certificate gives the
        // same limits (EASA.A.274, pages 32 to 34). The arm of the tail tank is
        // valid for the 2a.
        Preset {
            id: "ventus-2a",
            name: "Ventus 2a",
            alternative_names: &["Ventus 2", "Ventus 2ax"],
            // 2a/2b maintenance manual, page 6.6.2
            seats: Some(Seats::One {
                arm: Some(mm(-455.)),
            }),
            // 2a/2b manual, page 6.2.2
            trim_ballast: trim_ballast(2., -1635.),
            typical_empty_mass: Some(kg(225.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(15),
                // DMSt, page 3
                dmst_index: Some(115.),
                // OLC
                olc_handicap: Some(115.),
                // 2a/2b manual, page 2.3
                min_approach_speed: Some(kmh(95.)),
                water_tanks: Some(&[TWO_PIECE_WING_TANK, small_tail_tank(3900.)]),
                ..TWO_PIECE_WING
            }],
            ..GLIDER
        },
        Preset {
            id: "ventus-2b",
            name: "Ventus 2b",
            alternative_names: &["Ventus 2"],
            // 2a/2b maintenance manual, page 6.6.2
            seats: Some(Seats::One {
                arm: Some(mm(-518.)),
            }),
            // 2a/2b manual, page 6.2.2
            trim_ballast: trim_ballast(2., -1745.),
            typical_empty_mass: Some(kg(225.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(17),
                // DMSt, page 3
                dmst_index: Some(114.),
                // OLC
                olc_handicap: Some(114.),
                // 2a/2b manual, page 2.3
                min_approach_speed: Some(kmh(95.)),
                water_tanks: Some(&[TWO_PIECE_WING_TANK, small_tail_tank(4050.)]),
                ..TWO_PIECE_WING
            }],
            ..GLIDER
        },
        // The 2bx has the wing of the 2b with Maughmer winglets, but another
        // fuselage and tail (EASA.A.274, page 39). The optional tail tank is
        // therefore not in the list. The approach speed also stays empty, because it
        // depends on the maximum mass without water, and the fuselage of later
        // aircraft can be heavier (page 38).
        Preset {
            id: "ventus-2bx",
            name: "Ventus 2bx",
            alternative_names: &["Ventus 2b"],
            // 2bx web page
            typical_empty_mass: Some(kg(235.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(599),
                // DMSt, page 3
                dmst_index: Some(114.),
                // OLC
                olc_handicap: Some(115.),
                water_tanks: Some(&[TWO_PIECE_WING_TANK]),
                ..TWO_PIECE_WING
            }],
            ..GLIDER
        },
        Preset {
            id: "ventus-2c",
            name: "Ventus 2c",
            // 2c web page, page 1
            typical_empty_mass: Some(kg(264.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(18),
                    ..FIRST_GENERATION_15M
                },
                PresetConfiguration {
                    weglide_id: Some(88),
                    ..FIRST_GENERATION_18M
                },
            ],
            ..GLIDER
        },
        // From serial number 82 (EASA.A.274, page 40)
        Preset {
            id: "ventus-2cx",
            name: "Ventus 2cx",
            alternative_names: &["Ventus 2c"],
            // 2cx manual, page 1.4.3
            typical_empty_mass: Some(kg(310.)),
            trim_ballast: LARGE_FUSELAGE_BALLAST,
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(18),
                    ..second_generation_glider(SECOND_GENERATION_15M)
                },
                PresetConfiguration {
                    weglide_id: Some(490),
                    ..second_generation_glider(SECOND_GENERATION_18M)
                },
            ],
            ..GLIDER
        },
        // The 2cx with a smaller fuselage, from serial number 107 (EASA.A.274, page
        // 45)
        Preset {
            id: "ventus-2cxa",
            name: "Ventus 2cxa",
            alternative_names: &["Ventus 2c", "Ventus 2cx"],
            // 2cxa manual, page 1.4.3
            typical_empty_mass: Some(kg(310.)),
            trim_ballast: SMALL_FUSELAGE_BALLAST,
            configurations: &[
                second_generation_glider(small_fuselage(SECOND_GENERATION_15M, 583, 115.)),
                second_generation_glider(small_fuselage(SMALL_FUSELAGE_18M, 582, 121.)),
            ],
            ..GLIDER
        },
        Preset {
            id: "ventus-2ct",
            name: "Ventus 2cT",
            // 2c web page, page 2
            typical_empty_mass: Some(kg(310.)),
            // EASA.A.301, page 38: both tanks minus unusable fuel. The fixed tank with
            // 13.5 L is an option, but the 2c web page gives the capacity of both
            // tanks.
            fuel: turbo_fuel(12.5 + 13.5 - 1.),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(20),
                    ..FIRST_GENERATION_15M
                },
                PresetConfiguration {
                    weglide_id: Some(90),
                    ..FIRST_GENERATION_18M
                },
            ],
            ..TURBO
        },
        // From serial number 108 (EASA.A.301, page 35)
        Preset {
            id: "ventus-2cxt",
            name: "Ventus 2cxT",
            alternative_names: &["Ventus 2cT"],
            trim_ballast: LARGE_FUSELAGE_BALLAST,
            // EASA.A.301, page 38: total minus unusable fuel
            fuel: turbo_fuel(13.5 - 0.5),
            typical_empty_mass: Some(kg(355.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(20),
                    ..SECOND_GENERATION_15M
                },
                PresetConfiguration {
                    weglide_id: Some(491),
                    ..SECOND_GENERATION_18M
                },
            ],
            ..TURBO
        },
        // The 2cxT with a smaller fuselage (EASA.A.301, page 42)
        Preset {
            id: "ventus-2cxat",
            name: "Ventus 2cxaT",
            alternative_names: &["Ventus 2cT", "Ventus 2cxT"],
            trim_ballast: SMALL_FUSELAGE_BALLAST,
            // EASA.A.301, page 38: total minus unusable fuel
            fuel: turbo_fuel(8.3 - 0.5),
            typical_empty_mass: Some(kg(355.)),
            configurations: &[
                small_fuselage(SECOND_GENERATION_15M, 706, 115.),
                small_fuselage(SMALL_FUSELAGE_18M, 705, 121.),
            ],
            ..TURBO
        },
        // The 2cM and the 2cxM can fly with 15 m only without the engine
        // (EASA.A.301, page 31, and 2cxM manual, page 1.4.3). The limits for 15 m
        // are valid for this case.
        Preset {
            id: "ventus-2cm",
            name: "Ventus 2cM",
            typical_empty_mass: Some(kg(395.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(19),
                    ..FIRST_GENERATION_15M
                },
                PresetConfiguration {
                    weglide_id: Some(89),
                    ..with_engine(FIRST_GENERATION_18M)
                },
            ],
            ..SELF_LAUNCH
        },
        // From serial number 137 (EASA.A.301, page 26)
        Preset {
            id: "ventus-2cxm",
            name: "Ventus 2cxM",
            alternative_names: &["Ventus 2cM"],
            trim_ballast: LARGE_FUSELAGE_BALLAST,
            typical_empty_mass: Some(kg(395.)),
            configurations: &[
                self_launch(PresetConfiguration {
                    weglide_id: Some(19),
                    // Page 4.5.3.3
                    flaps: Some(Flaps::Settings {
                        reference_mass: Some(kg(430.)),
                        settings: &flap_settings(
                            [
                                Some(230.),
                                Some(183.),
                                Some(155.),
                                Some(120.),
                                Some(108.),
                                Some(80.),
                            ],
                            None,
                            MAX_FLAP_SPEEDS_X,
                        ),
                    }),
                    ..SECOND_GENERATION_15M
                }),
                // The limit for a self-launch is 585 kg (EASA.A.301, page 31).
                self_launch(with_engine(PresetConfiguration {
                    weglide_id: Some(492),
                    // Page 5.2.2, the upper end of the range from 70 to 80 km/h
                    stall_speed: stall_speed(80., 565.),
                    ..second_generation_18m(
                        // Page 5.3.2.2, for the lower mass
                        Polar::from_points(
                            [
                                (kmh(90.), mps(0.55)),
                                (kmh(130.), mps(0.79)),
                                (kmh(170.), mps(1.42)),
                            ],
                            kg(490.),
                        ),
                        // Page 4.5.3.3
                        Flaps::Settings {
                            reference_mass: Some(kg(490.)),
                            settings: &flap_settings(
                                [
                                    Some(206.),
                                    Some(192.),
                                    Some(155.),
                                    Some(108.),
                                    Some(95.),
                                    Some(84.),
                                ],
                                None,
                                MAX_FLAP_SPEEDS_X,
                            ),
                        },
                    )
                })),
            ],
            ..SELF_LAUNCH
        },
        // The certificate calls this variant Ventus-2cFES. The trim ballast is not in
        // the preset, because the motor is in the nose.
        Preset {
            id: "ventus-2cxa-fes",
            name: "Ventus 2cxa FES",
            alternative_names: &["Ventus 2c FES"],
            seats: SEAT,
            // Battery manual, page 4, and EASA.A.301, page 46 (number of batteries)
            propulsion_equipment: &[Equipment {
                name: "FES batteries",
                mass: kg(2. * 15.7),
                arm: None,
            }],
            // EASA.A.301, page 44
            engine: Some(Engine::Sustainer(Drive::Electric)),
            configurations: &[PresetConfiguration {
                // EASA.A.301, page 47, does not give these speeds.
                max_winch_launch_speed: None,
                max_aerotow_speed: None,
                max_landing_gear_speed: None,
                ..small_fuselage(SMALL_FUSELAGE_18M, 548, 121.)
            }],
            ..Preset::EMPTY
        },
    ],
};
