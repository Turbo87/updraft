use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};
use updraft_units::Speed;

// Sources:
//
// - "CS manual": Flight Manual Astir CS, August 1975, revision 9, November 2005,
//   English edition
// - "German CS manual": the German edition of the CS manual, with the same revision
// - "CS 77 manual": Flight Manual Astir CS 77 and Astir CS Jeans, February 1977,
//   with changed pages up to March 1985. The edition for the Jeans, June 1977, is
//   the same manual with crossed-out text about water and the retractable landing
//   gear.
// - "II manual": Flight Handbook Club Astir II and Standard Astir II, February
//   1980, with changed pages up to June 2003
// - "French II manual": Manuel de vol G 102 S Astir Standard II, edition 1,
//   September 1980
// - "III manual": Flight Handbook G 102 Club Astir III, Club Astir III b, and
//   Standard Astir III, January 1981
// - "III maintenance manual": Maintenance Handbook Club Astir III, Club Astir
//   III b, and Standard Astir III, January 1981
// - "EASA.A.250": Type certificate data sheet EASA.A.250, issue 04, December 2011
// - "EASA.A.603": Type certificate data sheet EASA.A.603, issue 01, January 2023
// - "G33EU": FAA type certificate data sheet G33EU, revision 3, September 1984
// - "TN": technical notes of Grob for the G 102
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// TN 306-40 of October 2007 lists the current revision of each manual. The flight
// manuals above are current. A newer revision of the III maintenance manual, April
// 2002, was not available.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The DMSt list, the OLC list, and WeGlide do not distinguish the II and the III.
// The Club Astir III b shares the preset of the Club Astir III. It has an
// additional nose wheel, but the same values in the III manual.
//
// The Astir CS TOP, CS 77 TOP, and CS Jeans TOP have a removable engine above the
// fuselage (EASA.A.603, pages 42 to 59). They are missing, because their manual was
// not available, and no source gives a polar with the engine.

/// The values that all variants share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        // II manual and III manual, page 6. The CS manual and the CS 77 manual give no
        // wing area, but all variants have the same span, and EASA.A.250 describes no
        // other wing area.
        wing_area: Some(m2(12.4)),
        // EASA.A.250, pages 7, 12, 16, 20, 25, 28, 32, and 36. The manuals give
        // 250 km/h for rough air, which is equal to the VNE.
        vra: Some(kmh(170.)),
        // CS manual, page 5, CS 77 manual, page 4, and II manual and III manual,
        // page 8
        va: Some(kmh(170.)),
        max_winch_launch_speed: Some(kmh(120.)),
        max_aerotow_speed: Some(kmh(170.)),
        // CS manual, page 5, CS 77 manual, page 4, French II manual, page 2.7, and
        // G33EU, page 2. The Club variants have the same airbrakes as the Standard
        // variants.
        max_airbrake_speed: Some(kmh(250.)),
        // German CS manual, page 15, and II manual and III manual, page 8. The CS
        // manual, page 17, and the CS 77 manual, page 15, give 50 kt.
        min_approach_speed: Some(kmh(90.)),
        flaps: Some(Flaps::None),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The values that the CS, the CS 77, and the CS Jeans share.
///
/// The polar is the curve for 450 kg. CS manual, page 20, and CS 77 manual, page 18.
///
/// This is a mass with water. The presets do not use the curve for 350 kg on the
/// same page, because it does not agree with the table above it. The curve gives a
/// best glide ratio of about 42, and the table gives 37.3. The curve for 450 kg
/// agrees with both columns of the table.
///
/// The edition for the Jeans has the label of the curve for 450 kg crossed out,
/// because the Jeans has no water. The polar is too good for its fixed landing gear.
const FIRST_GENERATION: PresetConfiguration = PresetConfiguration {
    // DMSt, page 5
    dmst_index: Some(96.),
    // OLC
    olc_handicap: Some(96.),
    // CS manual, page 5, and CS 77 manual, page 4. The manuals do not say how VNE
    // decreases with altitude.
    vne: Some(Vne {
        speed: kmh(250.),
        constant_up_to: None,
        table: &[],
    }),
    ..base(Polar::from_points(
        [
            (kmh(90.), mps(0.68)),
            (kmh(130.), mps(1.07)),
            (kmh(170.), mps(1.92)),
        ],
        kg(450.),
    ))
};

/// The values that the II and the III share.
const fn second_generation(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // II manual and III manual, page 8. In 2001, TN 306-36/2 reduced the VNE of the
        // III to 165 km/h. The limit is 250 km/h again after the installation of
        // additional mass balance (TN 306-36/3).
        vne: Some(Vne {
            speed: kmh(250.),
            constant_up_to: Some(feet(6500.)),
            table: const {
                &[
                    (feet(10000.), kmh(237.)),
                    (feet(13000.), kmh(225.)),
                    (feet(16500.), kmh(213.)),
                    (feet(19000.), kmh(202.)),
                ]
            },
        }),
        ..base(polar)
    }
}

/// A variant with a fixed landing gear and without water.
const fn club(configuration: PresetConfiguration, stall_speed: Speed) -> PresetConfiguration {
    PresetConfiguration {
        stall_speed: Some(StallSpeed {
            speed: stall_speed,
            mass: Some(kg(380.)),
        }),
        // CS 77 manual, page 4, II manual and III manual, page 9, and EASA.A.250, pages
        // 17, 21, 29, and 33
        max_takeoff_mass: Some(kg(380.)),
        // EASA.A.250, pages 16, 20, 28, and 32
        water_tanks: Some(&[]),
        ..configuration
    }
}

/// The stall speed of the Club Astir II and III at 380 kg. II manual and III manual,
/// page 17.
///
/// This speed is probably too low. The same table gives 70 km/h for 450 kg, which is
/// 64 km/h for 380 kg. The preset cannot use that speed, because 450 kg is above the
/// maximum mass.
const CLUB_STALL_SPEED: Speed = kmh(60.);

/// A variant with a retractable landing gear and water tanks.
const fn standard(
    configuration: PresetConfiguration,
    water_tanks: &'static [WaterTank],
) -> PresetConfiguration {
    PresetConfiguration {
        // CS manual, page 5, CS 77 manual, page 4, and II manual and III manual, page 9
        max_takeoff_mass: Some(kg(450.)),
        // German CS manual, page 14, and II manual and III manual, page 17. The CS
        // manual, page 14, and the CS 77 manual, page 12, give 38 kt. The II manual and
        // the III manual also give 60 km/h for 380 kg, which is too low for the speed at
        // 450 kg.
        stall_speed: Some(StallSpeed {
            speed: kmh(70.),
            mass: Some(kg(450.)),
        }),
        water_tanks: Some(water_tanks),
        // CS manual, page 5, and CS 77 manual, page 4, only for the extended gear.
        // French II manual, page 2.7, and III manual, page 8, also for the operation.
        max_landing_gear_speed: Some(kmh(250.)),
        ..configuration
    }
}

/// The tanks are in the nose of the wing. They are optional (EASA.A.250, pages 7,
/// 12, 24, and 36).
const fn tanks(capacity: f64, arm: Option<f64>) -> WaterTank {
    WaterTank {
        name: "Wing",
        capacity: liters(capacity),
        // CS manual, page 14, CS 77 manual, page 12, and II manual and III manual, page
        // 20a
        dump_time: Some(seconds(180)),
        arm: match arm {
            Some(arm) => Some(mm(arm)),
            None => None,
        },
    }
}

const fn center_of_gravity(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

const fn seat(arm: f64) -> Option<Seats> {
    Some(Seats::One { arm: Some(mm(arm)) })
}

/// The loading of the II. The trim weights are an option (TN 102-11).
///
/// The CS, the CS 77, and the CS Jeans can also have six weights (TN 102-9), but no
/// source gives their mass.
const LOADING_II: Preset = Preset {
    // II manual, pages 29 and 32. The French II manual gives -475 mm on page 2.3, but
    // this does not agree with the limits for the empty aircraft in both manuals.
    seats: seat(-633.),
    // French II manual, page 2.7. No source gives the arm.
    trim_ballast: Some(TrimBallast {
        name: "Cockpit",
        max_mass: kg(6. * 1.25),
        piece_mass: Some(kg(1.25)),
        arm: None,
    }),
    ..LOADING
};

/// The loading of the III.
const LOADING_III: Preset = Preset {
    // III maintenance manual, page 16, and G33EU, page 2
    seats: seat(-552.),
    // III manual, page 9. No source gives the arm.
    trim_ballast: Some(TrimBallast {
        name: "Cockpit",
        max_mass: kg(8.6),
        piece_mass: Some(kg(8.6)),
        arm: None,
    }),
    ..LOADING
};

/// The manuals do not give the arm of the baggage.
const LOADING: Preset = Preset {
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "Astir",
    presets: &[
        Preset {
            id: "astir-cs",
            name: "Astir CS",
            alternative_names: &["Astir", "Grob Astir CS", "G 102 Astir CS"],
            // CS manual, page 6, and G33EU, page 1. The German CS manual, page 6, gives
            // -485 mm, but this does not agree with the limits for the empty aircraft on
            // page 18 of both editions.
            seats: seat(-475.),
            typical_empty_mass: Some(kg(255.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(152),
                // CS manual, page 6, for the serial numbers up to 1437. The limits are
                // 310 to 480 mm for the serial numbers 1438 to 1536. These aircraft have
                // a swept leading edge (EASA.A.250, page 10), which is the datum. The
                // preset has the limits of the older aircraft, because there are more of
                // them.
                center_of_gravity_limits: center_of_gravity(250., 425.),
                // Capacity: CS manual, page 14. Arm: G33EU, page 1.
                ..standard(FIRST_GENERATION, &[tanks(2. * 50., Some(226.))])
            }],
            ..LOADING
        },
        Preset {
            id: "astir-cs-77",
            name: "Astir CS 77",
            alternative_names: &["Grob Astir CS 77", "G 102 Astir CS 77"],
            // CS 77 manual, page 5
            seats: seat(-485.),
            typical_empty_mass: Some(kg(255.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(153),
                // CS 77 manual, page 5
                center_of_gravity_limits: center_of_gravity(310., 480.),
                // CS 77 manual, page 12. No source gives the arm. The preset does not
                // use the arm of the CS, because that aircraft has other center of gravity
                // limits.
                ..standard(FIRST_GENERATION, &[tanks(2. * 50., None)])
            }],
            ..LOADING
        },
        Preset {
            id: "jeans-astir",
            name: "Astir CS Jeans",
            alternative_names: &[
                "Jeans Astir",
                "Astir Jeans",
                "Grob Jeans Astir",
                "G 102 Astir CS Jeans",
            ],
            // CS 77 manual, page 5
            seats: seat(-485.),
            typical_empty_mass: Some(kg(248.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(173),
                // DMSt, page 5
                dmst_index: Some(93.),
                // OLC
                olc_handicap: Some(93.),
                // CS 77 manual, page 5
                center_of_gravity_limits: center_of_gravity(310., 480.),
                // CS 77 manual, page 13, upper end of the range for the stall warning
                ..club(FIRST_GENERATION, kt(35.))
            }],
            ..LOADING
        },
        Preset {
            id: "club-astir",
            name: "Club Astir II",
            alternative_names: &["Club Astir", "Grob Club Astir", "G 102 Club Astir II"],
            typical_empty_mass: Some(kg(260.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(180),
                // DMSt, page 5
                dmst_index: Some(91.),
                // OLC
                olc_handicap: Some(91.),
                // II manual, page 9
                center_of_gravity_limits: center_of_gravity(310., 460.),
                // II manual, page 27
                ..club(
                    second_generation(Polar::from_points(
                        [
                            (kmh(90.), mps(0.68)),
                            (kmh(130.), mps(1.21)),
                            (kmh(170.), mps(2.44)),
                        ],
                        kg(350.),
                    )),
                    CLUB_STALL_SPEED,
                )
            }],
            ..LOADING_II
        },
        Preset {
            id: "standard-astir-ii",
            name: "Standard Astir II",
            alternative_names: &["Std. Astir II", "Grob Std. Astir II", "G 102 Standard II"],
            typical_empty_mass: Some(kg(255.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(275),
                // DMSt, page 5
                dmst_index: Some(100.),
                // OLC
                olc_handicap: Some(100.),
                // II manual, page 9. The French II manual gives 440 mm for the aft limit on
                // page 2.3, but EASA.A.250, page 25, agrees with the II manual.
                center_of_gravity_limits: center_of_gravity(310., 460.),
                // Capacity: II manual, page 20a. Arm: II manual, page 32. The French II
                // manual gives 306 mm on page 2.3.
                ..standard(
                    // II manual, page 27
                    second_generation(Polar::from_points(
                        [
                            (kmh(90.), mps(0.64)),
                            (kmh(130.), mps(1.12)),
                            (kmh(170.), mps(2.16)),
                        ],
                        kg(350.),
                    )),
                    &[tanks(2. * 50., Some(315.))],
                )
            }],
            ..LOADING_II
        },
        Preset {
            id: "g-102-club",
            name: "Club Astir III",
            alternative_names: &[
                "Club Astir",
                "Grob Club Astir",
                "G 102 Club Astir III",
                "Club Astir III b",
                "G 102 Club Astir III b",
            ],
            typical_empty_mass: Some(kg(248.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(180),
                // DMSt, page 5
                dmst_index: Some(91.),
                // OLC
                olc_handicap: Some(91.),
                // III manual, page 9
                center_of_gravity_limits: center_of_gravity(310., 480.),
                // III manual, page 26a. The diagram gives no mass for this curve. The
                // similar diagram in the II manual, page 27, gives 350 kg for the Club
                // Astir II. The table in the III manual, page 26, is for 380 kg, but the
                // curve is too steep for this mass.
                ..club(
                    second_generation(Polar::from_points(
                        [
                            (kmh(90.), mps(0.69)),
                            (kmh(130.), mps(1.24)),
                            (kmh(170.), mps(2.48)),
                        ],
                        kg(350.),
                    )),
                    CLUB_STALL_SPEED,
                )
            }],
            ..LOADING_III
        },
        Preset {
            id: "standard-astir-iii",
            name: "Standard Astir III",
            alternative_names: &[
                "Std. Astir III",
                "Grob Std. Astir III",
                "G 102 Standard III",
            ],
            typical_empty_mass: Some(kg(255.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(275),
                // DMSt, page 5
                dmst_index: Some(100.),
                // OLC
                olc_handicap: Some(100.),
                // III manual, page 9
                center_of_gravity_limits: center_of_gravity(310., 480.),
                // Capacity: III manual, page 20a. Arm: III maintenance manual, page 16,
                // and G33EU, page 2.
                ..standard(
                    // III manual, page 26a
                    second_generation(Polar::from_points(
                        [
                            (kmh(90.), mps(0.65)),
                            (kmh(130.), mps(1.17)),
                            (kmh(170.), mps(2.24)),
                        ],
                        kg(350.),
                    )),
                    &[tanks(2. * 45., Some(276.))],
                )
            }],
            ..LOADING_III
        },
    ],
};
