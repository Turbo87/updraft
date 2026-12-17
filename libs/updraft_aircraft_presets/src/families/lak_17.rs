use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
    WaterTank,
};

// Sources:
//
// - "A manual": Flight Manual LAK-17A, issue 2, April 2004, without revisions
// - "AT manual": Flight Manual LAK-17AT, March 2006, without revisions
// - "A FES manual": Flight Manual LAK-17A FES, document LAK-17A-FES-AFM-01-00,
//   revision 1.0, February 2026
// - "B manual": Flight Manual LAK-17B, March 2012, revision 1, December 2014. It
//   covers only 18 m.
// - "BT manual": Flight Manual LAK-17BT, April 2015, without revisions. It covers
//   15 m, 18 m, and 21 m, and its title page calls it preliminary.
// - "B FES manual": Flight Manual LAK-17B FES, issue 2, revision 3, December 2017.
//   It covers 15 m, 18 m, and 21 m, and its title page calls it preliminary. The
//   approved manual of October 2017 covers only 18 m and has the same values.
// - "B FES maintenance manual": Maintenance Manual LAK-17B FES, revision 5, November
//   2018
// - "C FES manual": Flight Manual LAK-17C FES, document LAK-17C-FES-AFM-01-00,
//   revision 0.4, January 2024. It covers only 18 m.
// - "B web page" and "C FES web page": product pages LAK-17B and LAK-17C FES of
//   the manufacturer, retrieved on 2026-12-13
// - "EASA.A.083": Type certificate data sheet EASA.A.083, issue 12, March 2026
// - "BT brochure": LAK-17B and LAK-17BT, brochure of the manufacturer, archived on
//   2011-06-17
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The LAK-17A, AT, and A FES have the first wing. The LAK-17B, BT, B FES, and C FES
// have a newer wing with other airfoils and areas. The certificate calls the
// LAK-17B and BT by their older names LAK-17A and LAK-17AT, from serial number 201
// (EASA.A.083, pages 7 and 12).
//
// EASA.A.083 contains the newer wing only with 18 m. The manufacturer also has
// manuals and data for 15 m and 21 m. The LAK-17C FES has no configuration for
// 21 m. Only the DMSt list and the OLC list contain it.

/// The speeds that all variants except the LAK-17C FES share. Page 2-3 of all
/// manuals.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        max_winch_launch_speed: Some(kmh(140.)),
        max_aerotow_speed: Some(kmh(160.)),
        max_landing_gear_speed: Some(kmh(205.)),
        ..PresetConfiguration::with_polar(polar)
    }
}

const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

const fn stall_speed(speed: f64, mass: Option<f64>) -> Option<StallSpeed> {
    Some(StallSpeed {
        speed: kmh(speed),
        mass: match mass {
            Some(mass) => Some(kg(mass)),
            None => None,
        },
    })
}

const fn flap_setting(
    name: &'static str,
    switch_speed: Option<f64>,
    max_speed: f64,
) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: match switch_speed {
            Some(speed) => Some(kmh(speed)),
            None => None,
        },
        max_speed: Some(kmh(max_speed)),
    }
}

/// V<sub>NE</sub> for all spans except 21 m. Page 2-2 of all manuals. The manuals give
/// steps, and each speed is the limit up to its altitude.
const VNE: Option<Vne> = Some(Vne {
    speed: kmh(275.),
    constant_up_to: Some(meters(4000.)),
    table: &[
        (meters(5000.), kmh(260.)),
        (meters(6000.), kmh(245.)),
        (meters(8000.), kmh(220.)),
        (meters(10000.), kmh(195.)),
    ],
});

/// The tail tank of all variants.
///
/// - Capacity: A manual, page 6.9, and page 6-8 or 6-9 of the other manuals
/// - Dump time: A manual, page 4.10, AT manual, page 4-12, A FES manual, page 4-15,
///   B manual, page 4-9, BT manual, page 4-13, B FES manual, page 4-14, and C FES
///   manual, page 4-16
/// - Arm: A manual, page 6.7, and page 6-6 of the other manuals
const TAIL: WaterTank = WaterTank {
    name: "Tail",
    capacity: liters(8.),
    dump_time: Some(seconds(90)),
    arm: Some(mm(4003.)),
};

/// The wing tanks. The manuals give one dump time and one arm for all of them, on
/// the same pages as for the tail tank.
const fn wing_tank(name: &'static str, capacity: f64) -> WaterTank {
    WaterTank {
        name,
        capacity: liters(capacity),
        dump_time: Some(seconds(270)),
        arm: Some(mm(168.)),
    }
}

/// The values that the LAK-17A, AT, and A FES share.
const fn first_wing(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // A manual, page 2.5, AT manual, page 2-5, and A FES manual, page 2-6. The A FES
        // has a lower limit with 15 m.
        max_takeoff_mass: Some(kg(500.)),
        // A manual, page 6.9, and AT manual and A FES manual, page 6-8
        water_tanks: Some(const { &[wing_tank("Wing", 180.), TAIL] }),
        vne: VNE,
        // A manual, page 2.6, AT manual, page 2-6, and A FES manual, page 2-7, as the
        // speed for the load factors with extended airbrakes
        max_airbrake_speed: Some(kmh(275.)),
        // Page 2-3 (maximum speeds), A manual, page 4.8, AT manual, page 4-8, and A FES
        // manual, page 4-10 (ranges without water)
        flaps: Some(Flaps::Settings {
            reference_mass: None,
            settings: const {
                &[
                    flap_setting("-1", Some(150.), 275.),
                    flap_setting("0", Some(110.), 275.),
                    flap_setting("+1", Some(90.), 160.),
                    flap_setting("+2", None, 160.),
                    flap_setting("L", None, 160.),
                ]
            },
        }),
        // A manual, page 2.5, and AT manual and A FES manual, page 2-6
        center_of_gravity_limits: center_of_gravity_limits(182., 305.),
        ..base(polar)
    }
}

const fn first_wing_15m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "15m",
        name: Some("15 m"),
        // Page 1-4 of the three manuals
        wing_area: Some(m2(9.06)),
        // DMSt, page 3
        dmst_index: Some(113.),
        // OLC
        olc_handicap: Some(113.),
        ..first_wing(polar)
    }
}

const fn first_wing_18m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "18m",
        name: Some("18 m"),
        // Page 1-4 of the three manuals
        wing_area: Some(m2(9.8)),
        // DMSt, page 2
        dmst_index: Some(119.),
        // OLC
        olc_handicap: Some(118.),
        ..first_wing(polar)
    }
}

/// The values that both spans of the LAK-17A share.
const fn a(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2.4
        min_approach_speed: Some(kmh(90.)),
        // Pages 2.2 and 2.3. These limits are higher than for the LAK-17AT and A FES.
        vra: Some(kmh(205.)),
        va: Some(kmh(205.)),
        ..configuration
    }
}

/// The maneuvering and rough-air speed of all variants except the LAK-17A. Pages 2-2
/// and 2-3 of their manuals. EASA.A.083, page 10, gives 205 km/h for the LAK-17AT.
const fn lower_maneuvering_speed(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        vra: Some(kmh(190.)),
        va: Some(kmh(190.)),
        ..configuration
    }
}

/// The values that the LAK-17AT and the A FES share.
const fn powered_first_wing(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2-4
        min_approach_speed: Some(kmh(95.)),
        ..lower_maneuvering_speed(configuration)
    }
}

/// The polars for the lower mass. The AT manual and the A FES manual contain the same
/// diagram on page 5-4.
const POWERED_FIRST_WING_15M: PresetConfiguration =
    powered_first_wing(first_wing_15m(Polar::from_points(
        [
            (kmh(90.), mps(0.60)),
            (kmh(130.), mps(0.93)),
            (kmh(170.), mps(1.65)),
        ],
        kg(355.),
    )));
const POWERED_FIRST_WING_18M: PresetConfiguration =
    powered_first_wing(first_wing_18m(Polar::from_points(
        [
            (kmh(90.), mps(0.52)),
            (kmh(130.), mps(0.88)),
            (kmh(170.), mps(1.60)),
        ],
        kg(360.),
    )));

/// Adds the stall speed of the LAK-17AT. AT manual, page 5-3, flap L without water.
/// The manual does not give the mass.
const fn at(configuration: PresetConfiguration, weglide_id: u32) -> PresetConfiguration {
    PresetConfiguration {
        weglide_id: Some(weglide_id),
        stall_speed: stall_speed(85., None),
        ..configuration
    }
}

/// Adds the stall speed of the LAK-17A FES. A FES manual, page 5-3, flap L without
/// water. The manual does not give the mass.
const fn a_fes(configuration: PresetConfiguration, weglide_id: u32) -> PresetConfiguration {
    PresetConfiguration {
        weglide_id: Some(weglide_id),
        stall_speed: stall_speed(80., None),
        ..configuration
    }
}

/// The flap settings of the newer wing.
///
/// - Maximum speeds: page 2-3 of the manuals, and EASA.A.083, pages 6, 10, 15, and
///   30. Other pages of the manuals contradict this limit. They do not permit +2
///   above 160 km/h because of the control forces, and give the load factors for the
///   positive settings only for 160 km/h (B manual, pages 4-7 and 2-5).
/// - Ranges without water: B manual, page 4-7, BT manual, page 4-9, B FES manual,
///   page 4-10, and C FES manual, page 4-12
const fn newer_flap_settings(max_negative_speed: f64) -> [FlapSetting; 6] {
    [
        flap_setting("-1", None, max_negative_speed),
        flap_setting("0", Some(130.), max_negative_speed),
        flap_setting("+1", Some(100.), 190.),
        flap_setting("+2", Some(90.), 190.),
        flap_setting("+3", None, 190.),
        flap_setting("L", None, 190.),
    ]
}

/// The values that the LAK-17B, BT, B FES, and C FES share.
const fn newer_wing(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        vne: VNE,
        // B manual, page 2-5, and page 2-7 of the other manuals, as the speed for the
        // load factors with extended airbrakes
        max_airbrake_speed: Some(kmh(275.)),
        flaps: Some(Flaps::Settings {
            reference_mass: None,
            settings: const { &newer_flap_settings(275.) },
        }),
        // B manual, page 2-5, BT manual, page 2-7, and B FES manual and C FES manual,
        // page 2-6
        center_of_gravity_limits: center_of_gravity_limits(206., 328.),
        ..lower_maneuvering_speed(base(polar))
    }
}

/// The stall speed of the newer wing for flap L without water. Page 5-3 of the
/// manuals.
///
/// The manuals give the same speeds for all spans. They also give 83 km/h for the
/// maximum mass, but this is too low for the increase of the mass.
///
/// The mass is the maximum mass without water: B manual, page 2-4, and page 2-6 of
/// the other manuals.
const fn newer_wing_stall_speed(mass: f64) -> Option<StallSpeed> {
    stall_speed(80., Some(mass))
}

/// The newer wing with 15 m.
///
/// No manual contains a polar for this span, and the source of the polar is unknown.
const NEWER_WING_15M: PresetConfiguration = PresetConfiguration {
    id: "15m",
    name: Some("15 m"),
    // BT manual and B FES manual, page 1-5, B web page, and C FES web page
    wing_area: Some(m2(9.18)),
    // DMSt, page 3
    dmst_index: Some(113.),
    // OLC
    olc_handicap: Some(113.),
    // BT manual and B FES manual, page 2-6, B web page, and C FES web page
    max_takeoff_mass: Some(kg(550.)),
    // BT manual and B FES manual, page 1-3. The outer wings have no tanks. The B web
    // page gives higher capacities for all spans.
    water_tanks: Some(&[INNER_WING, TAIL]),
    stall_speed: newer_wing_stall_speed(440.),
    ..newer_wing(Polar::from_coefficients((1.45, -3., 2.26), kg(427.)))
};

/// The newer wing with 18 m. The page numbers are valid for all four manuals.
const NEWER_WING_18M: PresetConfiguration = PresetConfiguration {
    id: "18m",
    name: Some("18 m"),
    // Page 1-4, and BT manual and B FES manual, page 1-5
    wing_area: Some(m2(10.32)),
    // DMSt, page 2
    dmst_index: Some(119.),
    // OLC
    olc_handicap: Some(118.),
    // Page 2-6, and B manual, page 2-4
    max_takeoff_mass: Some(kg(600.)),
    // Page 1-3
    water_tanks: Some(&[INNER_WING, wing_tank("Tips", 30.), TAIL]),
    stall_speed: newer_wing_stall_speed(455.),
    // Page 5-4. All four manuals contain the same diagram.
    ..newer_wing(Polar::from_points(
        [
            (kmh(90.), mps(0.53)),
            (kmh(130.), mps(0.81)),
            (kmh(170.), mps(1.41)),
        ],
        kg(438.),
    ))
};

/// The newer wing with 21 m. The page numbers are valid for the BT manual and the
/// B FES manual.
///
/// No manual contains a polar for this span, and the source of the polar is unknown.
const NEWER_WING_21M: PresetConfiguration = PresetConfiguration {
    id: "21m",
    name: Some("21 m"),
    // Page 1-5, and B web page
    wing_area: Some(m2(11.58)),
    // DMSt, page 1
    dmst_index: Some(123.),
    // OLC
    olc_handicap: Some(122.),
    // Page 2-6, and B web page
    max_takeoff_mass: Some(kg(600.)),
    // Page 1-3
    water_tanks: Some(&[INNER_WING, wing_tank("Tips", 42.), TAIL]),
    stall_speed: newer_wing_stall_speed(468.),
    // Page 2-2, and B web page for the speed at low altitude. The manuals give steps,
    // and each speed is the limit up to its altitude.
    vne: Some(Vne {
        speed: kmh(220.),
        constant_up_to: Some(meters(4000.)),
        table: &[
            (meters(5000.), kmh(205.)),
            (meters(6000.), kmh(190.)),
            (meters(8000.), kmh(165.)),
            (meters(10000.), kmh(140.)),
        ],
    }),
    // Page 2-7
    max_airbrake_speed: Some(kmh(220.)),
    flaps: Some(Flaps::Settings {
        reference_mass: None,
        settings: &newer_flap_settings(220.),
    }),
    ..newer_wing(Polar::from_coefficients((1.23, -2.01, 1.3), kg(455.)))
};

/// Page 1-3 of the manuals for the LAK-17B, BT, B FES, and C FES.
const INNER_WING: WaterTank = wing_tank("Wing", 158.);

/// The values that all spans of the LAK-17BT and the B FES share, and those of the
/// LAK-17C FES. Page 2-4 of their manuals.
const fn powered_newer_wing(
    configuration: PresetConfiguration,
    weglide_id: u32,
) -> PresetConfiguration {
    PresetConfiguration {
        weglide_id: Some(weglide_id),
        min_approach_speed: Some(kmh(95.)),
        ..configuration
    }
}

/// Adds the landing gear speed of the LAK-17C FES. C FES manual, page 2-3.
const fn c_fes(configuration: PresetConfiguration, weglide_id: u32) -> PresetConfiguration {
    PresetConfiguration {
        max_landing_gear_speed: Some(kmh(190.)),
        ..powered_newer_wing(configuration, weglide_id)
    }
}

const FIN_BATTERY: Equipment = Equipment {
    name: "Fin battery",
    mass: kg(3.5),
    arm: Some(mm(4192.)),
};

/// The loading of all variants except the LAK-17A. Page 6-6 of their manuals.
///
/// The LAK-17AT and the BT can have the fin battery only with a pilot of 100 to
/// 110 kg (AT manual and BT manual, page 6-5).
///
/// The FES batteries are not in the list, because a flight without them needs a dummy
/// box of 16 kg for each battery (B FES maintenance manual, figure `2.5.3_02`).
const LOADING: Preset = Preset {
    // The arm is -520 mm with the seat at the rear and -670 mm with the seat at the
    // front. The manuals do not give an arm for a seat position between them.
    seats: Some(Seats::One { arm: None }),
    baggage_arm: Some(mm(150.)),
    removable_equipment: &[
        FIN_BATTERY,
        Equipment {
            name: "Baggage battery",
            mass: kg(2.6),
            arm: Some(mm(157.)),
        },
    ],
    trim_ballast: trim_ballast(2.),
    ..Preset::EMPTY
};

/// The holder takes three weights. A FES manual, BT manual, and C FES manual, page
/// 2-11, B manual, page 2-9, and B FES manual and AT manual, page 2-10.
const fn trim_ballast(piece_mass: f64) -> Option<TrimBallast> {
    Some(TrimBallast {
        name: "Nose",
        max_mass: kg(3. * piece_mass),
        piece_mass: Some(kg(piece_mass)),
        arm: Some(mm(-1785.)),
    })
}

/// The LAK-17AT and the BT. AT manual, page 2-5, and BT manual, pages 2-5 and 2-6. A
/// second fuel tank of 4.5 L is an option (EASA.A.083, page 10).
const TURBO: Preset = Preset {
    engine: Some(Engine::Sustainer(Drive::Petrol)),
    fuel: Some(Fuel {
        capacity: Some(liters(7.2)),
        consumption_per_hour: Some(liters(12.)),
        arm: None,
    }),
    ..LOADING
};

/// The LAK-17A FES and the B FES. EASA.A.083, pages 14 and 34.
const FES: Preset = Preset {
    engine: Some(Engine::Sustainer(Drive::Electric)),
    ..LOADING
};

pub(crate) const FAMILY: Family = Family {
    name: "LAK-17",
    presets: &[
        Preset {
            id: "lak-17a",
            name: "LAK-17A",
            engine: Some(Engine::None),
            // A manual, page 6.7. The fin battery must be in the aircraft during the flight,
            // but the empty mass excludes it (pages 6.3 and 6.5). The arm of the baggage
            // battery is different in all newer manuals. It fits the change of the center of
            // gravity that page 6.5 gives for this battery.
            removable_equipment: &[
                FIN_BATTERY,
                Equipment {
                    name: "Baggage battery",
                    mass: kg(2.6),
                    arm: Some(mm(520.)),
                },
            ],
            // A manual, page 6.7. The manual does not give the mass of one weight.
            trim_ballast: Some(TrimBallast {
                name: "Nose",
                max_mass: kg(5.),
                piece_mass: None,
                arm: Some(mm(-1785.)),
            }),
            typical_empty_mass: Some(kg(240.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(24),
                    // A manual, page 5.3, flap L, and page 2.5 (maximum mass without water)
                    stall_speed: stall_speed(69., Some(355.)),
                    // A manual, page 5.4, the dashed curve. The labels of the two curves for the
                    // lower masses are beside the wrong curve. The curves for 453 kg show the
                    // line style of each span.
                    ..a(first_wing_15m(Polar::from_points(
                        [
                            (kmh(90.), mps(0.53)),
                            (kmh(130.), mps(0.91)),
                            (kmh(170.), mps(1.74)),
                        ],
                        kg(285.),
                    )))
                },
                PresetConfiguration {
                    weglide_id: Some(93),
                    // A manual, page 5.3, flap L, and page 2.5 (maximum mass without water)
                    stall_speed: stall_speed(69., Some(360.)),
                    // A manual, page 5.4
                    ..a(first_wing_18m(Polar::from_points(
                        [
                            (kmh(90.), mps(0.50)),
                            (kmh(130.), mps(0.90)),
                            (kmh(170.), mps(1.79)),
                        ],
                        kg(295.),
                    )))
                },
            ],
            ..LOADING
        },
        Preset {
            id: "lak-17at",
            name: "LAK-17AT",
            // AT manual, page 6-8. The value is only an example for the loading table.
            typical_empty_mass: Some(kg(273.)),
            trim_ballast: trim_ballast(1.75),
            configurations: &[
                at(POWERED_FIRST_WING_15M, 25),
                at(POWERED_FIRST_WING_18M, 94),
            ],
            ..TURBO
        },
        Preset {
            id: "lak-17a-fes",
            name: "LAK-17A FES",
            // A FES manual, page 6-9. The value is only an example for the loading table.
            typical_empty_mass: Some(kg(273.)),
            configurations: &[
                PresetConfiguration {
                    // OLC, entry "LAK FES 17/15m"
                    olc_handicap: Some(114.),
                    // A FES manual, page 2-6
                    max_takeoff_mass: Some(kg(480.)),
                    ..a_fes(POWERED_FIRST_WING_15M, 749)
                },
                a_fes(POWERED_FIRST_WING_18M, 750),
            ],
            ..FES
        },
        // A fuselage tank of 55 L with an arm of 776 mm is an option. It empties in 4
        // minutes (B manual, pages 1-3, 4-9, and 6-6).
        //
        // The values for 15 m and 21 m come from the BT manual, because the wing is the
        // same. The approach speed for these spans is empty, because the B manual and the
        // BT manual give different speeds for 18 m.
        Preset {
            id: "lak-17b",
            name: "LAK-17B",
            alternative_names: &["LAK-17A"],
            // B web page, for 21 m
            typical_empty_mass: Some(kg(292.)),
            engine: Some(Engine::None),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(26),
                    ..NEWER_WING_15M
                },
                PresetConfiguration {
                    weglide_id: Some(95),
                    stall_speed: newer_wing_stall_speed(440.),
                    // B manual, page 2-4
                    min_approach_speed: Some(kmh(90.)),
                    ..NEWER_WING_18M
                },
                PresetConfiguration {
                    weglide_id: Some(419),
                    ..NEWER_WING_21M
                },
            ],
            ..LOADING
        },
        Preset {
            id: "lak-17bt",
            name: "LAK-17BT",
            alternative_names: &["LAK-17AT"],
            // BT brochure, page 2, for 18 m. It gives no value for 21 m.
            typical_empty_mass: Some(kg(306.)),
            configurations: &[
                powered_newer_wing(NEWER_WING_15M, 28),
                powered_newer_wing(NEWER_WING_18M, 97),
                powered_newer_wing(NEWER_WING_21M, 421),
            ],
            ..TURBO
        },
        Preset {
            id: "lak-17b-fes",
            name: "LAK-17B FES",
            typical_empty_mass: Some(kg(340.)),
            configurations: &[
                powered_newer_wing(NEWER_WING_15M, 27),
                powered_newer_wing(NEWER_WING_18M, 96),
                powered_newer_wing(NEWER_WING_21M, 420),
            ],
            ..FES
        },
        // The limit for a self-launch is 455 kg without water (C FES manual, page 2-9).
        //
        // The C FES web page gives the wing area, the maximum mass, and V<sub>NE</sub> for
        // 15 m. The other values for 15 m come from the B FES manual, because the wing is
        // the same.
        Preset {
            id: "lak-17c-fes",
            name: "LAK-17C FES",
            alternative_names: &["LAK-17C"],
            // EASA.A.083, page 28
            engine: Some(Engine::SelfLaunch(Drive::Electric)),
            typical_empty_mass: Some(kg(353.)),
            configurations: &[c_fes(NEWER_WING_15M, 621), c_fes(NEWER_WING_18M, 622)],
            ..LOADING
        },
    ],
};
