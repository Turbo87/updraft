use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, Flaps, Fuel, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "28-18 manual": Flight Manual ASW 28-18, October 2004, German edition
// - "TN 1", "TN 6", and "TN 9": Technical notes of Alexander Schleicher for the
//   ASW 28-18 E, with the manual pages that they change. "TN 6, page 2.15" is the
//   page 2.15 that TN 6 puts into the flight manual. The complete manuals of the E
//   were not available.
// - "EASA.A.017": Type certificate data sheet EASA.A.017, issue 02, March 2023
// - "EASA.A.034": Type certificate data sheet EASA.A.034, issue 04, December 2022
// - "28 brochure": ASW 28, Alexander Schleicher, 2003, English edition
// - "28 B brochure": ASW 28 B, Alexander Schleicher, March 2025
// - "28 B web page": ASW 28 B, Alexander Schleicher, retrieved on 2026-12-13
// - "28-18 web page": ASW 28-18, which also has the data of the E, Alexander Schleicher,
//   retrieved on 2026-12-17
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// A page number without the name of a source is a page of the 28-18 manual.
//
// The manuals of the ASW 28 and the ASW 28 B were not available. Their wing has the
// area, the aspect ratio, and the span of the ASW 28-18 with 15 m, and the same
// speed limits. They therefore share its polar, stall speed, and approach speed.
// They do not share its altitude for the constant V_NE. This altitude comes from a
// flutter limit (page 4.31), and the structure of their wing is different (web page
// of the ASW 28-18).
//
// Alexander Schleicher can convert a prepared ASW 28-18 to an ASW 28-18 E
// (technical note 3 of the ASW 28-18, April 2007). The E therefore shares the
// water tanks and the trim ballast of the ASW 28-18.
//
// The ASW 28 B has airbrakes with three panels and new winglets (28 B brochure,
// page 4). The ASW 28-18 (technical note 13, March 2023) and the E (technical note
// 24, March 2023) have options for such airbrakes and winglets, which do not change
// their limits. The DMSt list, the OLC list, and WeGlide do not distinguish the
// winglets.
//
// No source gives an arm. The pages with the arms are in the maintenance manuals,
// which were not available.
//
// The DMSt list and WeGlide also have an ASW 28 B with 18 m. It is not in the
// presets, because EASA.A.017 permits only 15 m for the ASW 28 B.

/// The polar with 15 m for the lowest mass in the diagram. Page 5.7.
///
/// The curve comes from a measurement of the ASW 28 in 2003 (page 5.6). The 28
/// brochure and the 28 B web page show another curve with a glide ratio of 45. It is
/// the same curve for both variants, so it does not include the new winglets of the
/// ASW 28 B.
const POLAR_15M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.60)),
        (kmh(130.), mps(0.97)),
        (kmh(160.), mps(1.59)),
    ],
    kg(330.),
);

/// The values that all variants share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2.4
        min_approach_speed: Some(kmh(100.)),
        // Pages 2.2 and 2.3, EASA.A.017, pages 5, 6, 11, and 15, and EASA.A.034, page 7
        vra: Some(kmh(200.)),
        va: Some(kmh(200.)),
        max_winch_launch_speed: Some(kmh(140.)),
        max_aerotow_speed: Some(kmh(170.)),
        max_landing_gear_speed: Some(kmh(200.)),
        flaps: Some(Flaps::None),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The values that the ASW 28 and the ASW 28 B share.
const ASW_28: PresetConfiguration = PresetConfiguration {
    id: "default",
    // EASA.A.017, pages 5 and 15
    wing_area: Some(m2(10.5)),
    // DMSt, page 4
    dmst_index: Some(108.),
    // EASA.A.017, pages 5 and 15
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: None,
        table: &[],
    }),
    // EASA.A.017, pages 6 and 16
    max_takeoff_mass: Some(kg(525.)),
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(222.),
        aft: mm(345.),
    })),
    // Page 5.4. The 28 brochure gives a minimum speed of 70 km/h for 325 kg.
    stall_speed: Some(StallSpeed {
        speed: kmh(65.),
        mass: Some(kg(330.)),
    }),
    ..base(POLAR_15M)
};

/// The wing tank of the ASW 28 or the ASW 28 B.
///
/// A tail tank is an option (EASA.A.017, pages 5 and 15), but no source gives its
/// capacity.
const fn wing_tank(capacity: f64) -> [WaterTank; 1] {
    [WaterTank {
        name: "Wing",
        capacity: liters(capacity),
        dump_time: None,
        arm: None,
    }]
}

/// The values that both spans of the ASW 28-18 and the E share.
const fn asw_28_18(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // Page 4.31. The table of the manual has steps. For example, 242 km/h is the
        // limit for all altitudes between 5000 and 7000 m. The manual also says that
        // the limits come from a constant true airspeed of 348 km/h.
        vne: Some(Vne {
            speed: kmh(270.),
            constant_up_to: Some(meters(5000.)),
            table: &[],
        }),
        // Page 2.10, as the speed for the load factors with extended airbrakes
        max_airbrake_speed: Some(kmh(270.)),
        // - Wing: page 6.6. Page 7.10 gives 200 L, and the web page of the ASW 28-18
        //   gives 190 L, but the table on page 6.6 shows that the tanks hold more.
        // - Tail: page 4.28. This tank is an option.
        // - Dump time of all tanks: page 4.27
        water_tanks: Some(
            const {
                &[
                    WaterTank {
                        name: "Wing",
                        capacity: liters(210.),
                        dump_time: Some(seconds(9 * 60)),
                        arm: None,
                    },
                    WaterTank {
                        name: "Tail",
                        capacity: liters(5.),
                        dump_time: Some(seconds(9 * 60)),
                        arm: None,
                    },
                ]
            },
        ),
        ..base(polar)
    }
}

const fn span_15m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "15m",
        name: Some("15 m"),
        // Page 1.4, and EASA.A.034, page 5
        wing_area: Some(m2(10.5)),
        // DMSt, page 4
        dmst_index: Some(108.),
        // OLC
        olc_handicap: Some(108.),
        // Page 2.8, and EASA.A.034, page 7
        max_takeoff_mass: Some(kg(525.)),
        // Page 2.9, and EASA.A.034, page 7. The diagram on page 5.12 has a narrower range
        // at low and at high masses.
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(227.),
            aft: mm(406.),
        })),
        ..asw_28_18(polar)
    }
}

const fn span_18m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "18m",
        name: Some("18 m"),
        // Page 1.4, and EASA.A.034, page 5
        wing_area: Some(m2(11.88)),
        // DMSt, page 2
        dmst_index: Some(114.),
        // OLC
        olc_handicap: Some(113.),
        // Page 2.8, and EASA.A.034, page 7
        max_takeoff_mass: Some(kg(575.)),
        // Page 2.9, and EASA.A.034, page 7. The diagram on page 5.12 has a narrower range
        // at low and at high masses.
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(233.),
            aft: mm(406.),
        })),
        ..asw_28_18(polar)
    }
}

/// The ASW 28-18. The polars are valid for the lowest mass in the diagrams.
const ASW_28_18_CONFIGURATIONS: &[PresetConfiguration] = &[
    PresetConfiguration {
        weglide_id: Some(447),
        // Page 5.4
        stall_speed: Some(StallSpeed {
            speed: kmh(65.),
            mass: Some(kg(330.)),
        }),
        ..span_15m(POLAR_15M)
    },
    PresetConfiguration {
        weglide_id: Some(106),
        // Page 5.4
        stall_speed: Some(StallSpeed {
            speed: kmh(66.),
            mass: Some(kg(345.)),
        }),
        // Page 5.8. The curves with 18 m are calculated from the measurement with 15 m
        // (page 5.6).
        ..span_18m(Polar::from_points(
            [
                (kmh(90.), mps(0.52)),
                (kmh(130.), mps(0.94)),
                (kmh(150.), mps(1.35)),
            ],
            kg(345.),
        ))
    },
];

/// The ASW 28-18 E.
///
/// The E is too heavy for the lowest mass in the diagrams. The empty mass is
/// 309 kg with 15 m and 322 kg with 18 m (TN 9, maintenance page 1.6). The polars
/// are therefore the curves for the next mass.
const ASW_28_18_E_CONFIGURATIONS: &[PresetConfiguration] = &[
    PresetConfiguration {
        weglide_id: Some(448),
        // TN 1, page 5.4
        stall_speed: Some(StallSpeed {
            speed: kmh(75.),
            mass: Some(kg(430.)),
        }),
        // Page 5.7
        ..span_15m(Polar::from_points(
            [
                (kmh(90.), mps(0.71)),
                (kmh(130.), mps(0.86)),
                (kmh(170.), mps(1.52)),
            ],
            kg(430.),
        ))
    },
    PresetConfiguration {
        weglide_id: Some(107),
        // TN 1, page 5.4
        stall_speed: Some(StallSpeed {
            speed: kmh(76.),
            mass: Some(kg(460.)),
        }),
        // Page 5.8
        ..span_18m(Polar::from_points(
            [
                (kmh(90.), mps(0.58)),
                (kmh(130.), mps(0.80)),
                (kmh(170.), mps(1.48)),
            ],
            kg(460.),
        ))
    },
];

/// The loading of the ASW 28-18 and the E.
const LOADING_28_18: Preset = Preset {
    seats: Some(Seats::One { arm: None }),
    // Page 7.12 (number and mass of the plates). The fin also has a compartment for a
    // battery or a trim weight of up to 5 kg, or 6 kg for the E (TN 9, maintenance
    // page 1.6).
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(6. * 1.11),
        piece_mass: Some(kg(1.11)),
        arm: None,
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "ASW 28",
    presets: &[
        Preset {
            id: "asw-28",
            name: "ASW 28",
            seats: Some(Seats::One { arm: None }),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(258.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(447),
                // OLC
                olc_handicap: Some(108.),
                // 28-18 manual, page 2.10, as the speed for the load factors with
                // extended airbrakes. Both variants have the same airbrakes.
                max_airbrake_speed: Some(kmh(270.)),
                // 28 brochure, page 2. The web page of the ASW 28 gives 180 L.
                water_tanks: Some(&wing_tank(200.)),
                ..ASW_28
            }],
            ..Preset::EMPTY
        },
        // The OLC list does not have the ASW 28 B, and no source gives the speed limit
        // of its airbrakes.
        Preset {
            id: "asw-28-b",
            name: "ASW 28 B",
            seats: Some(Seats::One { arm: None }),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(258.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(663),
                // 28 B web page
                water_tanks: Some(&wing_tank(180.)),
                ..ASW_28
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "asw-28-18",
            name: "ASW 28-18",
            typical_empty_mass: Some(kg(270.)),
            configurations: ASW_28_18_CONFIGURATIONS,
            ..LOADING_28_18
        },
        Preset {
            id: "asw-28-18-e",
            name: "ASW 28-18 E",
            alternative_names: &["ASW 28 E", "ASW 28 T", "ASW 28-18 T"],
            // 28-18 web page
            typical_empty_mass: Some(kg(325.)),
            // EASA.A.034, page 5
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // EASA.A.034, page 6, and TN 6, page 2.15. This is the fuselage tank
                // without the unusable fuel. One or two flexible wing tanks are an option.
                // For each of them, page 2.15 gives 3.5 L in the text and 5 L on the placard.
                capacity: Some(liters(5.7)),
                // TN 9, page 5.14: a full fuselage tank is sufficient for at least 30
                // minutes
                consumption_per_hour: Some(liters(5.7 * 60. / 30.)),
                arm: None,
            }),
            configurations: ASW_28_18_E_CONFIGURATIONS,
            ..LOADING_28_18
        },
    ],
};
