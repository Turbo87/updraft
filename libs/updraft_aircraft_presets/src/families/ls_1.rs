use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "LS 1-d manual": Flight Manual LS 1-d, January 2003. A newer manual for the
//   LS 1-0 to -d of May 2011 was not available.
// - "LS 1-f manual": Flight Manual LS 1-f, May 2011
// - "TN 57": Technical note 57, March 1999, for the LS 1-0 to -e
// - "TN 63": Technical note 63-LS, May 2017, with the changed pages of the LS 1-f
//   flight manual and the LS 1-f maintenance manual
// - "TN 64": Technical note 64-LS, August 2023, for the LS 1-0 to -d. The changed
//   manual pages were not available.
// - "EASA.A.095": Type certificate data sheet EASA.A.095, issue 13, March 2026
// - "G35EU": FAA type certificate data sheet G35EU for the LS 1-f, revision 2,
//   February 2023
// - "LBA 262": German type certificate data sheet 262, variant LS 1-c, issue 9,
//   February 2002
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers. It does
//   not contain the neo winglets of the LS 1-c and the LS 1-d.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The LS 1-f (45) is not a preset. It is an LS 1-f with larger water tanks, and
// the certificate covers only two aircraft (EASA.A.095, page 33).
//
// The DMSt list, the OLC list, and WeGlide also contain the LS 1-0 FG. The
// sources above give no separate limits for it.

/// The values that all variants share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        flaps: Some(Flaps::None),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The values that the LS 1-0 to -e share.
const LS_1_0_TO_E: PresetConfiguration = PresetConfiguration {
    // EASA.A.095, pages 8, 11, 14, 17, 21, and 25
    wing_area: Some(m2(9.74)),
    // EASA.A.095, pages 8, 11, 14, 17, and 22. The aft limit of the LS 1-e is
    // different.
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(210.),
        aft: mm(350.),
    })),
    // LS 1-d manual, page 32, for the wing loading of 30 kg/m². The diagram is
    // from December 1970 and has the title "LS1", so it is older than the LS 1-d.
    // All these variants have the same span and the same wing area.
    ..base(Polar::from_points(
        [
            (kmh(90.), mps(0.7)),
            (kmh(130.), mps(1.28)),
            (kmh(170.), mps(2.57)),
        ],
        kg(30. * 9.74),
    ))
};

/// The values that the LS 1-0, -a, -b, and -c share.
const LS_1_0_TO_C: PresetConfiguration = PresetConfiguration {
    // DMSt, page 5
    dmst_index: Some(98.),
    // OLC
    olc_handicap: Some(98.),
    // EASA.A.095, pages 7, 10, 13, and 16, describes no water tanks for these
    // variants. The option to install them is only for the LS 1-d (page 23).
    water_tanks: Some(&[]),
    // EASA.A.095, pages 8, 11, 14, and 17. The placard of the LS 1-c gives 220 km/h
    // for rough air (TN 64, page 3). No source gives the decrease of the VNE with
    // altitude.
    vra: Some(kmh(150.)),
    va: Some(kmh(150.)),
    vne: Some(Vne {
        speed: kmh(220.),
        constant_up_to: None,
        table: &[],
    }),
    max_winch_launch_speed: Some(kmh(110.)),
    max_aerotow_speed: Some(kmh(150.)),
    max_landing_gear_speed: Some(kmh(220.)),
    ..LS_1_0_TO_E
};

const LS_1_C: PresetConfiguration = PresetConfiguration {
    name: Some("Standard tips"),
    weglide_id: Some(146),
    // TN 64, pages 1 and 3, and EASA.A.095, page 17. The limit was 312 kg before
    // this technical note (LBA 262, page 3).
    max_takeoff_mass: Some(kg(332.)),
    ..LS_1_0_TO_C
};

const LS_1_D: PresetConfiguration = PresetConfiguration {
    name: Some("Standard tips"),
    weglide_id: Some(147),
    // DMSt, page 5
    dmst_index: Some(98.),
    // OLC
    olc_handicap: Some(98.),
    // LS 1-d manual, page 6
    max_takeoff_mass: Some(kg(341.)),
    // LS 1-d manual, page 26 (30 L in each wing) and page 27 (dump time). The tanks
    // are an option (EASA.A.095, pages 20 and 23).
    water_tanks: Some(&[wing_tank(60.)]),
    // LS 1-d manual, page 14. This is the upper end of the range from 60 to
    // 65 km/h without water.
    stall_speed: Some(StallSpeed {
        speed: kmh(65.),
        mass: None,
    }),
    // LS 1-d manual, page 15
    min_approach_speed: Some(kmh(90.)),
    // EASA.A.095, page 21
    vra: Some(kmh(160.)),
    va: Some(kmh(160.)),
    max_landing_gear_speed: Some(kmh(240.)),
    // LS 1-d manual, page 5. It does not give the decrease of the VNE with
    // altitude.
    vne: Some(Vne {
        speed: kmh(240.),
        constant_up_to: None,
        table: &[],
    }),
    max_winch_launch_speed: Some(kmh(120.)),
    max_aerotow_speed: Some(kmh(160.)),
    // LS 1-d manual, page 14
    max_airbrake_speed: Some(kmh(240.)),
    ..LS_1_0_TO_E
};

const LS_1_F: PresetConfiguration = PresetConfiguration {
    name: Some("Standard tips"),
    weglide_id: Some(271),
    // LS 1-f manual, page 1.3
    wing_area: Some(m2(9.75)),
    // DMSt, page 5
    dmst_index: Some(100.),
    // OLC
    olc_handicap: Some(100.),
    // LS 1-f manual, page 2.4
    max_takeoff_mass: Some(kg(390.)),
    // LS 1-f manual, page 2.4 (45 kg in each wing) and page 4.3 (dump time), and G35EU,
    // page 1 (arm)
    water_tanks: Some(&[WaterTank {
        arm: Some(mm(174.)),
        ..wing_tank(90.)
    }]),
    // LS 1-f manual, page 5.2. This is the upper end of the range from 65 to
    // 70 km/h without water.
    stall_speed: Some(StallSpeed {
        speed: kmh(70.),
        mass: None,
    }),
    // LS 1-f manual, page 4.11
    min_approach_speed: Some(kmh(90.)),
    // EASA.A.095, page 28. The LS 1-f manual, page 2.2, gives 250 km/h, but the
    // green arc on page 2.3 ends at 170 km/h.
    vra: Some(kmh(170.)),
    // LS 1-f manual, page 2.2
    va: Some(kmh(170.)),
    max_winch_launch_speed: Some(kmh(130.)),
    max_aerotow_speed: Some(kmh(170.)),
    max_landing_gear_speed: Some(kmh(250.)),
    // LS 1-f manual, page 4.13
    vne: Some(Vne {
        speed: kmh(250.),
        constant_up_to: Some(meters(2000.)),
        table: &[
            (meters(3000.), kmh(237.)),
            (meters(4000.), kmh(225.)),
            (meters(5000.), kmh(214.)),
            (meters(6000.), kmh(202.)),
            (meters(7000.), kmh(191.)),
            (meters(8000.), kmh(180.)),
            (meters(9000.), kmh(170.)),
            (meters(10000.), kmh(160.)),
        ],
    }),
    // LS 1-f manual, page 4.10
    max_airbrake_speed: Some(kmh(250.)),
    // LS 1-f manual, page 2.4
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(220.),
        aft: mm(420.),
    })),
    // LS 1-f manual, page 5.3, for the wing loading of 30 kg/m²
    ..base(Polar::from_points(
        [
            (kmh(90.), mps(0.69)),
            (kmh(130.), mps(1.29)),
            (kmh(170.), mps(2.57)),
        ],
        kg(30. * 9.75),
    ))
};

/// The wing tanks, which dump in about 2 minutes in both variants.
const fn wing_tank(capacity: f64) -> WaterTank {
    WaterTank {
        name: "Wing",
        capacity: liters(capacity),
        dump_time: Some(seconds(120)),
        arm: None,
    }
}

/// Adds the neo winglets to a configuration with standard tips.
///
/// Water is not permitted with the winglets (TN 63, page 2.4, and TN 64, pages 1
/// and 3).
///
/// The sources give no separate polar, stall speed, or approach speed for the
/// winglets, so these values are the ones of the standard tips. TN 63, page 5.2,
/// says only that the best glide ratio of the LS 1-f increases by about 2 points.
const fn neo(
    configuration: PresetConfiguration,
    weglide_id: u32,
    dmst_index: f64,
    olc_handicap: Option<f64>,
) -> PresetConfiguration {
    PresetConfiguration {
        id: "neo",
        name: Some("Neo winglets"),
        weglide_id: Some(weglide_id),
        // DMSt, page 5
        dmst_index: Some(dmst_index),
        // OLC
        olc_handicap,
        water_tanks: Some(&[]),
        ..configuration
    }
}

/// The loading of the LS 1-0 to -e.
///
/// The LS 1-d can also have a box for trim weights of 3.2 kg (LS 1-d manual,
/// page 18). They are not in the preset, because the manual does not give their
/// number.
const LOADING: Preset = Preset {
    // TN 57, page 1. This arm is valid for the minimum cockpit load and the aft
    // limit of the LS 1-0 to -d.
    seats: Some(Seats::One {
        arm: Some(mm(-558.)),
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "LS 1",
    presets: &[
        // The LS 1-a and the LS 1-b have the same limits (EASA.A.095, pages 8, 11,
        // and 14). Only the LS 1-0 has airbrakes at the trailing edge (page 7).
        Preset {
            id: "ls-1-0",
            name: "LS 1-0",
            alternative_names: &["LS 1", "LS 1-a", "LS 1-b"],
            configurations: &[PresetConfiguration {
                weglide_id: Some(145),
                // EASA.A.095, pages 8, 11, and 14
                max_takeoff_mass: Some(kg(312.)),
                ..LS_1_0_TO_C
            }],
            ..LOADING
        },
        Preset {
            id: "ls-1-c",
            name: "LS 1-c",
            alternative_names: &["LS 1"],
            typical_empty_mass: Some(kg(200.)),
            configurations: &[LS_1_C, neo(LS_1_C, 631, 99., None)],
            ..LOADING
        },
        Preset {
            id: "ls-1-d",
            name: "LS 1-d",
            alternative_names: &["LS 1"],
            typical_empty_mass: Some(kg(200.)),
            configurations: &[
                LS_1_D,
                PresetConfiguration {
                    // TN 64, pages 1 and 3
                    max_takeoff_mass: Some(kg(332.)),
                    // TN 64, page 3. The table for higher altitudes matches a
                    // constant true airspeed.
                    vne: Some(Vne {
                        speed: kmh(220.),
                        constant_up_to: Some(meters(2000.)),
                        table: &[],
                    }),
                    va: Some(kmh(150.)),
                    max_winch_launch_speed: Some(kmh(110.)),
                    max_aerotow_speed: Some(kmh(150.)),
                    // EASA.A.095, page 21. The placard gives 220 km/h for rough air
                    // (TN 64, page 3).
                    vra: Some(kmh(150.)),
                    max_landing_gear_speed: Some(kmh(220.)),
                    // The sources give no limit for the airbrakes with winglets.
                    max_airbrake_speed: None,
                    ..neo(LS_1_D, 627, 99., None)
                },
            ],
            ..LOADING
        },
        // The certificate covers only two aircraft (EASA.A.095, page 26). The flight
        // manual was not available. The LS 1-e has water tanks (page 24), but the
        // certificate does not give their capacity.
        Preset {
            id: "ls-1-e",
            name: "LS 1-e",
            alternative_names: &["LS 1"],
            configurations: &[PresetConfiguration {
                weglide_id: Some(270),
                // DMSt, page 5
                dmst_index: Some(100.),
                // OLC
                olc_handicap: Some(100.),
                // EASA.A.095, page 25
                max_takeoff_mass: Some(kg(341.)),
                vra: Some(kmh(160.)),
                va: Some(kmh(160.)),
                vne: Some(Vne {
                    speed: kmh(240.),
                    constant_up_to: None,
                    table: &[],
                }),
                max_winch_launch_speed: Some(kmh(120.)),
                max_aerotow_speed: Some(kmh(160.)),
                max_landing_gear_speed: Some(kmh(240.)),
                center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                    CenterOfGravityRange {
                        forward: mm(210.),
                        aft: mm(400.),
                    },
                )),
                ..LS_1_0_TO_E
            }],
            ..LOADING
        },
        Preset {
            id: "ls-1-f",
            name: "LS 1-f",
            alternative_names: &["LS 1"],
            // TN 63, page 2.2 of the maintenance manual. This arm is valid for the
            // minimum cockpit load and the aft limit. G35EU, page 1, gives "590 mm (+23.62
            // in.)", but 23.62 in are 600 mm.
            seats: Some(Seats::One {
                arm: Some(mm(-600.)),
            }),
            // G35EU, page 1
            baggage_arm: Some(mm(174.)),
            engine: Some(Engine::None),
            // TN 63, pages 2.2 and 2.4, gives the same maximum mass, speeds, and
            // center of gravity limits for the neo winglets. The table on page 4.13
            // is also the same.
            typical_empty_mass: Some(kg(230.)),
            configurations: &[LS_1_F, neo(LS_1_F, 507, 101., Some(101.))],
            ..Preset::EMPTY
        },
    ],
};
