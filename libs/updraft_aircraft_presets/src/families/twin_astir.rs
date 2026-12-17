use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, Flaps, Fuel, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "Twin Astir manual": Flight Handbook Twin Astir, June 1978, revision 9,
//   September 2004. It also covers the Twin Astir Trainer.
// - "German Twin Astir manual": retyped Flughandbuch Twin Astir, October 1977,
//   with changed pages up to May 1984
// - "II manual": Flight Handbook G 103 Twin II, December 1980, revision 5,
//   February 2006, for the serial numbers 3501 to 3729. It also covers the
//   Twin II Acro.
// - "US II manual": Flight Manual G 103 Twin II, September 1981, FAA issue,
//   revision 4, October 2003. It also covers the Twin II Acro.
// - "III Acro manual": Pilot's Operating Handbook G 103 C Twin III Acro, January
//   1989, revision 6, October 2003
// - "III Acro maintenance manual": Maintenance Manual G 103 C Twin III Acro,
//   January 1989
// - "SL manual": Pilot's Operating Handbook G 103 C Twin III SL, December 1991,
//   with changed pages up to October 1992
// - "EASA.A.250": Type certificate data sheet EASA.A.250, issue 04, December 2011
// - "G39EU": FAA type certificate data sheet G39EU, revision 9, August 2014
// - "G57EU": FAA type certificate data sheet G57EU, revision 2, March 1993
// - "TN": technical notes of Grob and Lindner for the G 103
// - "Johnson report": R. H. Johnson, A Flight Test Evaluation of the Grob 103
//   Twin II, Soaring, February 1983
// - "Twin Astir maintenance manual": Maintenance Handbook Twin Astir, in one document
//   with the Twin Astir manual
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// TN 315-68/1 of May 2006 and TN 869-24/1 of July 2009 list the current revision
// of each manual. The flight manuals are current, except the German Twin Astir
// manual and the SL manual. Their current revisions, September 2004 and July 2009,
// were not available. The later revisions of the SL manual do not change the pages
// that the preset uses. The flight manual of the Twin III was not available.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The Twin II Acro shares the preset of the Twin II. Its wing has a stronger
// structure, but its limits are equal without the optional reinforcement of the
// fuselage (TN 315-65/1, page 2). With the reinforcement, VA and VRA are 180 km/h
// (TN 315-66/1, page 3).
//
// Removable tips increase the span of the Twin III, Twin III Acro, and Twin III SL
// to 20 m (TN 315-59, TN 315-60, and TN 869-21). These configurations are missing,
// because the manual pages with their polars were not available.
//
// The Twin Astir with the serial number 3000 and the Trainer with the serial number
// 3001-T-1 have a VNE of 220 km/h and a maximum takeoff mass of 600 kg (EASA.A.250,
// pages 43 and 48).

/// The values that all variants share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        flaps: Some(Flaps::None),
        ..PresetConfiguration::with_polar(polar)
    }
}

const fn center_of_gravity(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

/// The wing of the Twin Astir, the Trainer, and the Twin II, with a span of 17.5 m.
const fn wing_17_5m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // Twin Astir manual and II manual, page 6
        wing_area: Some(m2(17.8)),
        // Twin Astir manual and II manual, page 7. EASA.A.250, page 41, gives 200 km/h
        // for VRA of the Twin Astir, but TN 315-64/3, page 2, limits it to 170 km/h.
        vra: Some(kmh(170.)),
        va: Some(kmh(170.)),
        max_winch_launch_speed: Some(kmh(120.)),
        max_aerotow_speed: Some(kmh(170.)),
        // Twin Astir manual, page 11, and US II manual, page 11
        max_airbrake_speed: Some(kmh(250.)),
        // Twin Astir manual and II manual, page 8
        center_of_gravity_limits: center_of_gravity(260., 460.),
        ..base(polar)
    }
}

/// The Twin Astir and the Trainer. The Trainer has a fixed landing gear and no
/// water tanks (Twin Astir manual, page 5a).
///
/// The manual shows one polar for both. The preset uses the curve for 560 kg on page
/// 29 of the Twin Astir manual, which agrees with the table above it. This polar is
/// probably too good at high speeds. The measured polars of the Twin II and the Twin
/// III have a much higher sink rate there, but no measurement of the Twin Astir was
/// available.
const TWIN_ASTIR: PresetConfiguration = PresetConfiguration {
    // Page 8
    max_takeoff_mass: Some(kg(650.)),
    // Page 22. The manual also gives 66 km/h for 470 kg, which is too low for the
    // speed at 650 kg.
    stall_speed: Some(StallSpeed {
        speed: kmh(80.),
        mass: Some(kg(650.)),
    }),
    // Page 7. Page 24 gives 100 km/h as the normal approach speed.
    min_approach_speed: Some(kmh(102.)),
    // German Twin Astir manual, page 6. The English manual has no speeds for
    // higher altitudes.
    vne: Some(Vne {
        speed: kmh(250.),
        constant_up_to: Some(meters(2000.)),
        table: &[
            (meters(3000.), kmh(237.)),
            (meters(4000.), kmh(225.)),
            (meters(5000.), kmh(213.)),
            (meters(6000.), kmh(202.)),
        ],
    }),
    ..wing_17_5m(Polar::from_points(
        [
            (kmh(90.), mps(0.70)),
            (kmh(130.), mps(1.07)),
            (kmh(170.), mps(1.88)),
        ],
        kg(560.),
    ))
};

/// The loading of the Twin Astir and the Trainer.
///
/// G39EU, page 2, gives the center of gravity as the position of the baggage, so
/// the arm is missing. Six trim weights in the front cockpit are an option (TN
/// 103-1), but no source gives their mass.
const TWIN_ASTIR_LOADING: Preset = Preset {
    // G39EU, page 1. The data sheet does not cover the Trainer, but the Trainer has
    // the same cockpit (Twin Astir manual, page 5a).
    seats: Some(Seats::Tandem {
        front_arm: Some(mm(-1140.)),
        rear_arm: Some(mm(11.)),
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

/// The wing of the Twin III, the Twin III Acro, and the Twin III SL, with a span of
/// 18 m.
const fn wing_18m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // III Acro manual, page 2.3A, SL manual, page 2.3, and TN 315-54, page 1
        max_winch_launch_speed: Some(kmh(140.)),
        ..base(polar)
    }
}

/// The Twin III and the Twin III Acro.
///
/// The polar is the measured curve in the III Acro manual, page 5.7. The wing area,
/// the stall speed, and the approach speed are also from this manual. Both variants
/// have the same wing and the same maximum mass.
const UNPOWERED_TWIN_III: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(288),
    // DMSt, page 8
    dmst_index: Some(97.),
    // OLC
    olc_handicap: Some(96.),
    // Page 1.5
    wing_area: Some(m2(17.5)),
    // III Acro manual, page 2.5, and EASA.A.250, page 63. The limit is 610 kg after the
    // modification for the 20 m tips (EASA.A.250, pages 65 and 71).
    max_takeoff_mass: Some(kg(600.)),
    // Page 5.5
    stall_speed: Some(StallSpeed {
        speed: kmh(72.),
        mass: Some(kg(600.)),
    }),
    // Page 2.4A
    min_approach_speed: Some(kmh(96.)),
    water_tanks: Some(&[]),
    // III Acro manual, page 2.5, and EASA.A.250, page 63
    center_of_gravity_limits: center_of_gravity(270., 480.),
    ..wing_18m(Polar::from_points(
        [
            (kmh(90.), mps(0.68)),
            (kmh(130.), mps(1.24)),
            (kmh(170.), mps(2.59)),
        ],
        kg(579.),
    ))
};

/// The loading of the Twin III, the Twin III Acro, and the Twin III SL.
///
/// The sources cover the Twin III Acro and the Twin III SL and give the same arms. No
/// available source gives the arms of the Twin III. The preset uses the same values,
/// because its datum and its center of gravity limits are equal to the Twin III Acro.
const TWIN_III_LOADING: Preset = Preset {
    // III Acro maintenance manual, page 7.10, and G57EU, page 2
    seats: Some(Seats::Tandem {
        front_arm: Some(mm(-1132.)),
        rear_arm: Some(mm(35.)),
    }),
    baggage_arm: Some(mm(810.)),
    // III Acro manual, page 6.4, and SL manual, page 6.3. This is the arm of both
    // weights. The arm of a single weight is -1543 mm.
    trim_ballast: Some(TrimBallast {
        name: "Cockpit",
        max_mass: kg(2. * 5.6),
        piece_mass: Some(kg(5.6)),
        arm: Some(mm(-1560.)),
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "Twin Astir",
    presets: &[
        Preset {
            id: "twin-astir-i",
            name: "Twin Astir",
            alternative_names: &[
                "Twin Astir I",
                "Twin Astir RG",
                "Grob Twin Astir",
                "Grob Twin Astir I",
                "G 103 Twin Astir",
                "Grob G 103 Twin Astir",
                "Grob 103 Twin Astir",
                "Twin 1",
                "G 103",
                "Grob 103",
                "Grob G 103",
            ],
            // Twin Astir maintenance manual, page 4
            typical_empty_mass: Some(kg(400.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(291),
                // DMSt, page 8
                dmst_index: Some(94.),
                // OLC
                olc_handicap: Some(94.),
                // Capacity and dump time: Twin Astir manual, page 24. Arm: G39EU, page 2,
                // which gives 45 L for each wing. The tanks are optional (EASA.A.250,
                // page 40).
                water_tanks: Some(
                    const {
                        &[WaterTank {
                            name: "Wing",
                            capacity: liters(2. * 50.),
                            dump_time: Some(seconds(240)),
                            arm: Some(mm(297.)),
                        }]
                    },
                ),
                ..TWIN_ASTIR
            }],
            ..TWIN_ASTIR_LOADING
        },
        Preset {
            id: "twin-astir-trainer",
            name: "Twin Astir Trainer",
            alternative_names: &[
                "G 103 Twin Astir Trainer",
                "Twin Astir Trainer FG",
                "G 103",
                "Grob 103",
                "Grob G 103",
            ],
            // Twin Astir maintenance manual, page 4. The value is for the Twin Astir with
            // a retractable landing gear.
            typical_empty_mass: Some(kg(400.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(296),
                // DMSt, page 8
                dmst_index: Some(92.),
                // OLC
                olc_handicap: Some(92.),
                water_tanks: Some(&[]),
                ..TWIN_ASTIR
            }],
            ..TWIN_ASTIR_LOADING
        },
        Preset {
            id: "twin-astir-ii",
            name: "Twin II",
            alternative_names: &[
                "Twin Astir II",
                "Grob Twin Astir II",
                "G 103 Twin Astir II",
                "G 103 Twin II",
                "Grob 103 Twin II",
                "Grob G 103 Twin II",
                "Grob Twin II",
                "Twin 2",
                "G 103 Twin 2",
                "Twin II Acro",
                "Grob Twin II Acro",
                "G 103 A Twin II",
                "G 103 A Twin II Acro",
                "Grob G 103 A Twin II Acro",
                "Grob 103 Acro",
                "G 103",
                "Grob 103",
                "Grob G 103",
            ],
            // II manual, page 26. G39EU, page 2, gives the center of gravity as the
            // position of the baggage, so the arm is missing.
            seats: Some(Seats::Tandem {
                front_arm: Some(mm(-1150.)),
                rear_arm: Some(mm(40.)),
            }),
            // US II manual, page 14. The II manual for older aircraft has no trim weights
            // and requires ballast in the seat (page 8). No source gives the arm.
            trim_ballast: Some(TrimBallast {
                name: "Cockpit",
                max_mass: kg(2. * 5.6),
                piece_mass: Some(kg(5.6)),
                arm: None,
            }),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(390.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(295),
                // DMSt, page 8
                dmst_index: Some(92.),
                // OLC
                olc_handicap: Some(93.),
                // Page 8
                max_takeoff_mass: Some(kg(580.)),
                // Page 17. The manual also gives 66 km/h for 470 kg.
                stall_speed: Some(StallSpeed {
                    speed: kmh(75.),
                    mass: Some(kg(580.)),
                }),
                // Page 7
                min_approach_speed: Some(kmh(95.)),
                // US II manual, page 7. The II manual has no speeds for higher altitudes.
                // The table has steps. For example, 237 km/h is the limit from 6500 to
                // 10,000 ft (G39EU, page 2).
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
                water_tanks: Some(&[]),
                // Johnson report, page 37, figure 2, for the aircraft in factory condition.
                // The preset does not use the polar of the manufacturer (II manual, page
                // 24), because its sink rates are much lower than the measured ones. At
                // 170 km/h, it gives 1.85 m/s for 580 kg.
                ..wing_17_5m(Polar::from_points(
                    [
                        (kmh(90.), mps(0.77)),
                        (kmh(130.), mps(1.26)),
                        (kmh(170.), mps(2.45)),
                    ],
                    lb(1234.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "twin-astir-iii",
            name: "Twin III",
            alternative_names: &[
                "Twin Astir III",
                "Grob Twin Astir III",
                "G 103 Twin III",
                "G 103 C Twin III",
                "Grob G 103 C Twin III",
                "Twin 3",
                "Grob G 103 C Twin 3",
                "G 103",
                "Grob 103",
                "Grob G 103",
            ],
            typical_empty_mass: Some(kg(390.)),
            configurations: &[PresetConfiguration {
                // EASA.A.250, page 63, and TN 315-54, page 1
                vra: Some(kmh(194.)),
                va: Some(kmh(175.)),
                max_aerotow_speed: Some(kmh(175.)),
                // TN 315-54, page 1
                max_airbrake_speed: Some(kmh(260.)),
                // TN 315-54, page 2. The calculation repeats the table. The preset has the
                // limit of an aircraft without the modification for the 20 m tips, because
                // the table belongs to it. After the modification, the limit is 250 km/h,
                // also with the 18 m tips (EASA.A.250, page 65).
                vne: Some(Vne {
                    speed: kmh(260.),
                    constant_up_to: Some(meters(2000.)),
                    table: &[],
                }),
                ..UNPOWERED_TWIN_III
            }],
            ..TWIN_III_LOADING
        },
        Preset {
            id: "twin-astir-iii-acro",
            name: "Twin III Acro",
            alternative_names: &[
                "Twin Astir III",
                "Grob Twin Astir III",
                "G 103 Twin III",
                "G 103 C Twin III",
                "Grob G 103 C Twin III",
                "G 103 Twin III Acro",
                "G 103 C Twin III Acro",
                "Grob G 103 C Twin III Acro",
                "Grob Twin 3 Acro",
                "Twin 3",
                "Grob G 103 C Twin 3",
                "G 103",
                "Grob 103",
                "Grob G 103",
            ],
            configurations: &[PresetConfiguration {
                // Pages 2.3A and 2.11, for aircraft without the optional reinforcement of
                // the fuselage (TN 315-66). With the reinforcement, VNE and the airbrake
                // limit are 280 km/h, VRA is 200 km/h, and VA and the aerotow limit are
                // 185 km/h (pages 2.3 and 2.11). EASA.A.250, page 68, gives only the higher
                // values for VNE, VRA, VA, and aerotow.
                vra: Some(kmh(170.)),
                va: Some(kmh(170.)),
                max_aerotow_speed: Some(kmh(170.)),
                max_airbrake_speed: Some(kmh(250.)),
                // Page 4.16. The table has steps. For example, 240 km/h is the limit from
                // 3000 to 5000 m.
                vne: Some(Vne {
                    speed: kmh(250.),
                    constant_up_to: Some(meters(3000.)),
                    table: &[
                        (meters(5000.), kmh(240.)),
                        (meters(7000.), kmh(215.)),
                        (meters(9000.), kmh(190.)),
                        (meters(11000.), kmh(165.)),
                    ],
                }),
                ..UNPOWERED_TWIN_III
            }],
            ..TWIN_III_LOADING
        },
        Preset {
            id: "g-103-c-iii-sl",
            name: "Twin III SL",
            alternative_names: &[
                "Twin Astir III SL",
                "G 103 Twin III SL",
                "G 103 C Twin III SL",
            ],
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            // SL manual, page 2.5. The capacity is the usable fuel in the fuselage tank.
            // Aircraft with a variable pitch propeller also have a wing tank with 47 L as
            // standard. The consumption is for 70 % power. It is 22 L/h at takeoff power.
            // No source gives the arm.
            fuel: Some(Fuel {
                capacity: Some(liters(31.)),
                consumption_per_hour: Some(liters(16.)),
                arm: None,
            }),
            typical_empty_mass: Some(kg(500.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(290),
                // DMSt, page 8
                dmst_index: Some(95.),
                // OLC
                olc_handicap: Some(96.),
                // SL manual, page 1.5
                wing_area: Some(m2(17.52)),
                // SL manual, page 2.6
                max_takeoff_mass: Some(kg(710.)),
                // SL manual, page 5.4. The manual also gives 64 km/h for 560 kg, which is
                // too low for the speed at 710 kg.
                stall_speed: Some(StallSpeed {
                    speed: kmh(78.),
                    mass: Some(kg(710.)),
                }),
                // SL manual, page 2.4
                min_approach_speed: Some(kmh(107.)),
                // SL manual, page 2.3. The table for VNE has steps. For example, 237 km/h
                // is the limit from 2000 to 3000 m.
                vra: Some(kmh(175.)),
                va: Some(kmh(175.)),
                max_aerotow_speed: Some(kmh(140.)),
                vne: Some(Vne {
                    speed: kmh(248.),
                    constant_up_to: Some(meters(2000.)),
                    table: &[
                        (meters(3000.), kmh(237.)),
                        (meters(5000.), kmh(214.)),
                        (meters(7000.), kmh(192.)),
                        (meters(9000.), kmh(171.)),
                    ],
                }),
                // SL manual, page 2.7, from the load factor with extended airbrakes
                max_airbrake_speed: Some(kmh(248.)),
                water_tanks: Some(&[]),
                // SL manual, page 2.7
                center_of_gravity_limits: center_of_gravity(280., 490.),
                // SL manual, page 5.11. The preset does not use the curve for 579 kg on the
                // same page. Its best glide ratio is about 40, but the manual gives 38 for
                // 710 kg. The curve for 710 kg agrees with this value and with the measured
                // polar of the Twin III Acro.
                ..wing_18m(Polar::from_points(
                    [
                        (kmh(90.), mps(0.70)),
                        (kmh(130.), mps(1.10)),
                        (kmh(170.), mps(2.12)),
                    ],
                    kg(710.),
                ))
            }],
            ..TWIN_III_LOADING
        },
    ],
};
