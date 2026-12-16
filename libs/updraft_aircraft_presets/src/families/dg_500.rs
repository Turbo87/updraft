use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "Trainer manual": Flight Manual DG-500 ELAN Trainer, December 1990, with the
//   revisions up to TN 348/16, February 2004
// - "20 manual": Flight Manual DG-500/20 ELAN, June 1995, with the revisions up to
//   TN 348/15, January 2001. It contains the pages of the DG-500/22 ELAN that
//   are also valid for the DG-500/20 ELAN.
// - "22 manual": Flight Manual DG-500/22 ELAN, December 1990, with the revisions
//   up to TN 348/20, May 2008, German edition. The copy has the pages 4.15, 5.5,
//   6.5, 6.7, 6.9, and 7.9 of April 1989.
// - "Orion manual": Flight Manual DG-500 ELAN Orion, November 1995, with the
//   revisions up to TN 348/15, January 2001
// - "M manual": Flight Manual DG-500M, February 1991, revision 8, May 2010
// - "MB manual": Flight Manual DG-500MB, July 1999, revision 3, July 2002
// - "Maintenance manual": Maintenance Manual DG-500 for all variants without an
//   engine, December 2009, September 2011
// - "EASA.A.233": Type certificate data sheet EASA.A.233, issue 5, November 2025
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The current revisions of all flight manuals are from July 2019. Complete copies
// were not available.
//
// A page number without the name of a manual is valid for the flight manuals of
// all variants that use the value.
//
// All arms have the same datum: the leading edge of the wing at the root rib.

/// The wing areas in m², which convert the wing loadings to masses. EASA.A.233,
/// page 8, gives 16.65 m² for the Trainer.
const WING_AREA_18M: f64 = 16.6;
const WING_AREA_20M: f64 = 17.59;
const WING_AREA_20M_ORION: f64 = 17.6;
const WING_AREA_22M: f64 = 18.29;

/// Trainer manual, page 5.6. The Orion manual has a performance table for 18 m
/// (page 5.5), but no polar curve. Both variants have the same span and wing
/// area, and their tables agree.
///
/// The printed curve has a bend near 154 km/h, which a quadratic curve cannot
/// follow. The calculated sink rate there is up to 0.17 m/s higher.
const POLAR_18M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.66)),
        (kmh(130.), mps(1.08)),
        (kmh(170.), mps(2.27)),
    ],
    kg(35. * WING_AREA_18M),
);

/// Orion manual, page 5.6, for the lower wing loading
const POLAR_20M_ORION: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.6)),
        (kmh(130.), mps(1.03)),
        (kmh(170.), mps(1.89)),
    ],
    kg(35. * WING_AREA_20M_ORION),
);

/// The curve for 35 kg/m² from the 20 manual, page 5.6. The MB manual has the same
/// curve on page 5.8.
const POLAR_20M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.56)),
        (kmh(130.), mps(0.94)),
        (kmh(170.), mps(1.76)),
    ],
    kg(35. * WING_AREA_20M),
);

/// The curve for 35 kg/m² from the 22 manual, page 5.6. The M manual has the same
/// curve on page 5.7, and the MB manual has it on page 5.9.
const POLAR_22M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.56)),
        (kmh(130.), mps(0.92)),
        (kmh(170.), mps(1.72)),
    ],
    kg(35. * WING_AREA_22M),
);

/// The values that all variants share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        // Page 2.3. The table is on page 4.11 of the Trainer manual, page 4.15 of the
        // 20 manual, the 22 manual, and the Orion manual, page 4.25 of the M manual, and
        // page 4.25 of the MB manual. A constant true airspeed gives speeds that are
        // 1 km/h higher than the table.
        vne: Some(Vne {
            speed: kmh(270.),
            constant_up_to: Some(meters(2000.)),
            table: const {
                &[
                    (meters(3000.), kmh(256.)),
                    (meters(4000.), kmh(243.)),
                    (meters(5000.), kmh(230.)),
                    (meters(6000.), kmh(218.)),
                ]
            },
        }),
        // Page 2.3
        max_winch_launch_speed: Some(kmh(140.)),
        // Page 2.6 of the 20 manual, the 22 manual, and the Orion manual, and page 2.8
        // of the M manual and the MB manual. The table of the load factors permits
        // extended airbrakes at V<sub>NE</sub>. The Trainer manual has no such load
        // factor, but it permits this speed on page 3.3.
        max_airbrake_speed: Some(kmh(270.)),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// Sets V<sub>RA</sub>, V<sub>A</sub>, and the maximum speeds for aerotow and for
/// the landing gear, which are equal in each manual (page 2.3).
const fn maneuvering_speed(speed: f64, configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        vra: Some(kmh(speed)),
        va: Some(kmh(speed)),
        max_aerotow_speed: Some(kmh(speed)),
        max_landing_gear_speed: Some(kmh(speed)),
        ..configuration
    }
}

const fn stall_speed(speed: f64, mass: f64) -> Option<StallSpeed> {
    Some(StallSpeed {
        speed: kmh(speed),
        mass: Some(kg(mass)),
    })
}

const fn center_of_gravity_limits(forward: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(480.),
    }))
}

/// Adds the values that all variants without an engine share.
const fn glider(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2.4
        min_approach_speed: Some(kmh(100.)),
        // Page 2.5
        center_of_gravity_limits: center_of_gravity_limits(185.),
        ..configuration
    }
}

/// The Trainer with a retractable landing gear.
const TRAINER: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(366),
    // DMSt, page 8
    dmst_index: Some(100.),
    // OLC
    olc_handicap: Some(100.),
    // Trainer manual, page 1.4
    wing_area: Some(m2(WING_AREA_18M)),
    // Trainer manual, page 2.5
    max_takeoff_mass: Some(kg(615.)),
    // Trainer manual, page 5.4. The table has 33 and 37 kg/m², which are equally
    // close to the polar. The preset uses the higher one.
    stall_speed: stall_speed(72., 37. * WING_AREA_18M),
    flaps: Some(Flaps::None),
    // Maintenance manual, page 1.13
    water_tanks: Some(&[]),
    ..maneuvering_speed(205., glider(base(POLAR_18M)))
};

// The Orion can also have end plates instead of wing tips, for a span of 17.2 m.
// They have no configuration, because the Orion manual gives no polar for them.

/// The values of the Orion for both spans.
///
/// The maximum mass is 625 kg in the aerobatic category, which is approved only
/// for 17.2 and 18 m (Orion manual, pages 2.5 and 2.6).
const fn orion(configuration: PresetConfiguration, wing_area: f64) -> PresetConfiguration {
    PresetConfiguration {
        // Orion manual, page 1.4
        wing_area: Some(m2(wing_area)),
        // Orion manual, page 2.5
        max_takeoff_mass: Some(kg(750.)),
        // Orion manual, page 5.4. The table has 33 and 37 kg/m², which are equally close
        // to the polar. The preset uses the higher one.
        stall_speed: stall_speed(75., 37. * wing_area),
        flaps: Some(Flaps::None),
        water_tanks: Some(const { &[LARGE_WING_TANK, TANK_A, TANK_B] }),
        ..maneuvering_speed(190., glider(configuration))
    }
}

const ORION_18M: PresetConfiguration = PresetConfiguration {
    id: "18m",
    name: Some("18 m"),
    // The DMSt list, the OLC list, and WeGlide have the entry "DG 505 6 Orion"
    // without a span. Its index is the one of the Trainer, which also has 18 m.
    weglide_id: Some(367),
    // DMSt, page 8
    dmst_index: Some(100.),
    // OLC
    olc_handicap: Some(100.),
    ..orion(base(POLAR_18M), WING_AREA_18M)
};

const ORION_20M: PresetConfiguration = PresetConfiguration {
    id: "20m",
    name: Some("20 m"),
    weglide_id: Some(361),
    // DMSt, page 8, entry "DG 500 20m"
    dmst_index: Some(104.),
    // OLC
    olc_handicap: Some(104.),
    ..orion(base(POLAR_20M_ORION), WING_AREA_20M_ORION)
};

/// Adds the values that all variants with flaps share.
///
/// - Stall speed: page 5.4
/// - Maximum flap speeds: page 2.3
/// - Switch speeds: page 5.7 of the 20 manual and the 22 manual, page 5.8 of the M
///   manual, and page 5.10 of the MB manual, for 35 kg/m². The manuals give no
///   lower end for setting +10 and no range for setting L.
///
/// The M manual shows a lever with the additional settings -15, L1, and L2 (page
/// 7.5). The limitations section does not have them, and the MB manual shows the
/// lever without them on the same page.
const fn flapped(configuration: PresetConfiguration, wing_area: f64) -> PresetConfiguration {
    PresetConfiguration {
        wing_area: Some(m2(wing_area)),
        stall_speed: stall_speed(64., 35. * wing_area),
        flaps: Some(Flaps::Settings {
            reference_mass: Some(kg(35. * wing_area)),
            settings: const {
                &[
                    flap("-10", Some(160.), 270.),
                    flap("-5", Some(130.), 270.),
                    flap("0", Some(95.), 270.),
                    flap("+5", Some(75.), 197.),
                    flap("+10", None, 197.),
                    flap("L", None, 150.),
                ]
            },
        }),
        ..maneuvering_speed(197., configuration)
    }
}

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

/// The wing area comes from page 1.4 of the 20 manual and page 1.6 of the MB
/// manual.
const fn flapped_20m() -> PresetConfiguration {
    PresetConfiguration {
        // DMSt, page 8
        dmst_index: Some(104.),
        // OLC
        olc_handicap: Some(104.),
        ..flapped(base(POLAR_20M), WING_AREA_20M)
    }
}

/// The wing area comes from page 1.4 of the 22 manual, page 1.5 of the M manual,
/// and page 1.6 of the MB manual.
const fn flapped_22m() -> PresetConfiguration {
    PresetConfiguration {
        // DMSt, page 1
        dmst_index: Some(110.),
        // OLC
        olc_handicap: Some(110.),
        ..flapped(base(POLAR_22M), WING_AREA_22M)
    }
}

/// Adds the values that the DG-500/20 and the DG-500/22 share.
const fn flapped_glider(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2.5
        max_takeoff_mass: Some(kg(750.)),
        water_tanks: Some(&[LARGE_WING_TANK]),
        ..glider(configuration)
    }
}

/// Adds the values that the DG-500M and the DG-500MB share.
const fn self_launcher(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2.4
        min_approach_speed: Some(kmh(105.)),
        // Page 2.7
        center_of_gravity_limits: center_of_gravity_limits(255.),
        ..configuration
    }
}

/// - Capacity: 20 manual and 22 manual, page 6.4, and Orion manual, page 6.3
/// - Dump time: the capacity divided by the rate of 0.5 L/s from page 4.14. The
///   manuals do not say if this is the rate of one tank or of both tanks. The
///   preset uses the longer time.
/// - Arm: 22 manual and Orion manual, page 6.9, and 20 manual, page 6.8
const LARGE_WING_TANK: WaterTank = WaterTank {
    name: "Wing",
    capacity: liters(2. * 80.),
    dump_time: Some(seconds(160 * 2)),
    arm: Some(mm(243.)),
};

/// An option (page 1.5 of the M manual, and page 1.6 of the MB manual).
///
/// - Capacity: page 2.10
/// - Dump time: the capacity divided by the rate of 0.5 L/s from page 4.24. The
///   manuals do not say if this is the rate of one tank or of both tanks. The
///   preset uses the longer time.
/// - Arm: M manual, page 6.9, and MB manual, page 6.10
const SMALL_WING_TANK: WaterTank = WaterTank {
    name: "Wing",
    capacity: liters(2. * 50.),
    dump_time: Some(seconds(100 * 2)),
    arm: Some(mm(243.)),
};

/// The optional fin tank that balances the water in the wings.
///
/// - Capacity: Orion manual, pages 1.4 and 7.7
/// - Dump time: the upper limit from the maintenance manual, page 1.14
/// - Arm: Orion manual, page 6.9
///
/// For the serial numbers 5E155 to 5E159 and 5E164, technical note 348/8 of March
/// 1996 reduces the capacity to 5 kg.
const TANK_A: WaterTank = WaterTank {
    name: "Tail",
    capacity: liters(6.6),
    dump_time: Some(seconds(120)),
    arm: Some(mm(5032.)),
};

/// The optional fin tank that balances the mass of the rear pilot. The pilot can
/// empty it only on the ground.
///
/// - Capacity: page 1.4
/// - Arm: Orion manual, page 6.9, and MB manual, page 6.10
///
/// For the Orion with the serial numbers 5E155 to 5E159 and 5E164, technical note
/// 348/8 of March 1996 reduces the capacity to 10 kg.
///
/// The MB manual, page 6.4, gives a maximum mass of 750 kg with water in this tank.
/// This is an error in the translation. The German edition gives the normal limits
/// of 815 and 825 kg.
const TANK_B: WaterTank = WaterTank {
    name: "Trim",
    capacity: liters(12.3),
    dump_time: None,
    arm: Some(mm(5160.)),
};

/// The loading of all variants. The arms come from the Trainer manual, page 6.7,
/// the MB manual, page 6.10, and page 6.9 of the other manuals. The 22 manual does
/// not have the arm of the trim ballast. It comes from page 6.9 of the 20 manual,
/// which is a page of the DG-500/22.
const LOADING: Preset = Preset {
    // The values for a pilot of 85 kg and the aft limit of the center of gravity.
    // The arms are from -1362 to -1295 mm (front) and from -290 to -232 mm (rear)
    // for 55 to 110 kg and both limits.
    seats: Some(Seats::Tandem {
        front_arm: Some(mm(-1301.)),
        rear_arm: Some(mm(-237.)),
    }),
    baggage_arm: Some(mm(310.)),
    // An option from serial number 5E140. Trainer manual and 20 manual, page 7.9,
    // Orion manual, page 7.9, M manual, page 7.17, and MB manual, page 7.18.
    //
    // Older aircraft can have four weights of 2.16 kg in front of the rudder pedals,
    // with an arm of -2455 mm.
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(3. * 2.2),
        piece_mass: Some(kg(2.2)),
        arm: Some(mm(-1920.)),
    }),
    ..Preset::EMPTY
};

/// The loading of the variants without an engine.
///
/// They need a battery of 4.3 kg in the fin (page 6.3 of the Trainer manual and the
/// Orion manual, and page 6.4 of the 20 manual and the 22 manual). The empty mass
/// includes it (maintenance manual, section 5), so it is not removable equipment.
const GLIDER_LOADING: Preset = Preset {
    engine: Some(Engine::None),
    ..LOADING
};

/// The loading of the DG-500M and the DG-500MB.
const SELF_LAUNCHER_LOADING: Preset = Preset {
    // Page 1.4 of the M manual, and page 1.5 of the MB manual
    engine: Some(Engine::SelfLaunch(Drive::Petrol)),
    // The fuselage tank. Two wing tanks with 20 L each are an option.
    fuel: Some(Fuel {
        // Page 2.6: usable fuel
        capacity: Some(liters(39.)),
        // Page 4.19, which gives 25 to 29 L/h
        consumption_per_hour: Some(liters(29.)),
        // M manual, page 6.9, and MB manual, page 6.10
        arm: Some(mm(409.)),
    }),
    ..LOADING
};

pub(crate) const FAMILY: Family = Family {
    name: "DG-500",
    presets: &[
        Preset {
            id: "dg-500-trainer",
            name: "DG-500 Trainer",
            alternative_names: &["DG-500 ELAN Trainer", "DG-505"],
            typical_empty_mass: Some(kg(390.)),
            configurations: &[TRAINER],
            ..GLIDER_LOADING
        },
        // The Trainer with a fixed landing gear. The Trainer manual covers both
        // landing gears and gives the same values for them.
        Preset {
            id: "dg-500-trainer-fg",
            name: "DG-500 Trainer FG",
            alternative_names: &["DG-500 ELAN Trainer", "DG-505"],
            typical_empty_mass: Some(kg(390.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(284),
                // DMSt, page 8
                dmst_index: Some(98.),
                // OLC
                olc_handicap: Some(98.),
                max_landing_gear_speed: None,
                ..TRAINER
            }],
            ..GLIDER_LOADING
        },
        Preset {
            id: "dg-500-20",
            name: "DG-500/20",
            alternative_names: &["DG-500/20 ELAN", "DG-505"],
            typical_empty_mass: Some(kg(440.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(361),
                ..flapped_glider(flapped_20m())
            }],
            ..GLIDER_LOADING
        },
        Preset {
            id: "dg-500-22",
            name: "DG-500/22",
            alternative_names: &["DG-500/22 ELAN", "DG-505"],
            typical_empty_mass: Some(kg(445.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(439),
                ..flapped_glider(flapped_22m())
            }],
            ..GLIDER_LOADING
        },
        Preset {
            id: "dg-500-orion",
            name: "DG-500 Orion",
            alternative_names: &["DG-500 ELAN Orion", "DG-505 Orion", "DG-505"],
            typical_empty_mass: Some(kg(440.)),
            configurations: &[ORION_18M, ORION_20M],
            ..GLIDER_LOADING
        },
        Preset {
            id: "dg-500m",
            name: "DG-500M",
            alternative_names: &["DG-505"],
            typical_empty_mass: Some(kg(560.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(440),
                // M manual, page 2.7
                max_takeoff_mass: Some(kg(825.)),
                water_tanks: Some(&[SMALL_WING_TANK]),
                ..self_launcher(flapped_22m())
            }],
            ..SELF_LAUNCHER_LOADING
        },
        // The DG-500M with another engine. The tips are interchangeable only on aircraft
        // with an optional wing joint (MB manual, page 1.4).
        //
        // WeGlide has no DG-500MB. Its entry "DG 500M 20m" fits only this variant,
        // because the DG-500M has only 22 m (EASA.A.233, page 21).
        Preset {
            id: "dg-500mb",
            name: "DG-500MB",
            alternative_names: &["DG-505MB", "DG-505M", "DG-505"],
            typical_empty_mass: Some(kg(560.)),
            configurations: &[
                PresetConfiguration {
                    id: "20m",
                    name: Some("20 m"),
                    weglide_id: Some(362),
                    // MB manual, page 2.7
                    max_takeoff_mass: Some(kg(815.)),
                    water_tanks: Some(&[SMALL_WING_TANK, TANK_B]),
                    ..self_launcher(flapped_20m())
                },
                PresetConfiguration {
                    id: "22m",
                    name: Some("22 m"),
                    weglide_id: Some(440),
                    // MB manual, page 2.7
                    max_takeoff_mass: Some(kg(825.)),
                    water_tanks: Some(&[SMALL_WING_TANK, TANK_B]),
                    ..self_launcher(flapped_22m())
                },
            ],
            ..SELF_LAUNCHER_LOADING
        },
    ],
};
