use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "LS 8 manual": Flight Manual LS 8, LS 8-a, LS 8-18, LS 8-b, June 2016,
//   revision 0.3, December 2016
// - "LS 8-s manual": Flight Manual LS 8-s and LS 8-sb, April 2005, revision 2,
//   December 2011
// - "LS 8-st manual": Flight Manual LS 8-st, April 2005
// - "EASA.A.047": Type certificate data sheet EASA.A.047, issue 12, March 2026
// - "G14CE": FAA type certificate data sheet G14CE for the LS 8-a and the LS 8-18,
//   revision 3, February 2023
// - "Jet bulletin": M&D Flugzeugbau, Service Bulletin SB-MD20-001, LS8 Jet
//   Sustainer Installation (STC), August 2026
// - "Jet price list": M&D Flugzeugbau, Preisliste LS-8 Get the Jet, July 2026
// - "Jet web page" and "MD-TJ42 web page": M&D Flugzeugbau, retrieved on
//   2026-12-16
// - "EASA.E.099": Type certificate data sheet EASA.E.099 for the MD-TJ42 engine,
//   issue 2, May 2019
// - "LS 8-e web page": LS8-e neo, DG Aviation, archived on 2025-01-15
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-12, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The DMSt list, the OLC list, and WeGlide do not distinguish the LS 8, -a,
// -18, -b, -s, and -sb.
//
// The neo winglets have the span of 15 m. Revision 0.3 of the LS 8 manual adds
// them as "15m Dillinger Winglets", without other limits, another wing area,
// or another polar. The LS 8-s manual and the LS 8-st manual do not mention
// them, but DG Aviation permits them on all LS 8 (news of 2 February 2017 about
// TM8023). The configurations with neo winglets therefore share the values of
// the standard 15 m winglets.

/// The speeds and limits that all variants with a flight manual share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2-3 of the three flight manuals
        vne: Some(Vne {
            speed: kmh(280.),
            constant_up_to: Some(meters(2000.)),
            table: &[],
        }),
        max_winch_launch_speed: Some(kmh(140.)),
        max_landing_gear_speed: Some(kmh(280.)),
        max_airbrake_speed: Some(kmh(280.)),
        flaps: Some(Flaps::None),
        // LS 8 manual and LS 8-s manual, page 2-7, and LS 8-st manual, page 2-9
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(280.),
            aft: mm(400.),
        })),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The polar curves for the wing loading of 33 kg/m². The three flight manuals
/// contain the same diagram: LS 8 manual, page 5-4, LS 8-s manual, page 5-6,
/// and LS 8-st manual, page 5-10.
const POLAR_15M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.61)),
        (kmh(130.), mps(0.97)),
        (kmh(170.), mps(1.92)),
    ],
    kg(33. * 10.5),
);
const POLAR_18M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.53)),
        (kmh(130.), mps(0.92)),
        (kmh(170.), mps(1.88)),
    ],
    kg(33. * 11.4),
);

const SPAN_15M: PresetConfiguration = PresetConfiguration {
    id: "15m",
    name: Some("15 m"),
    weglide_id: Some(458),
    // Page 1-4 of the three flight manuals
    wing_area: Some(m2(10.5)),
    // DMSt, page 4
    dmst_index: Some(108.),
    // OLC
    olc_handicap: Some(108.),
    // LS 8 manual and LS 8-s manual, page 2-5, and LS 8-st manual, page 2-7
    max_takeoff_mass: Some(kg(525.)),
    ..base(POLAR_15M)
};

const SPAN_15M_NEO: PresetConfiguration = PresetConfiguration {
    id: "15m-neo",
    name: Some("15 m neo"),
    weglide_id: Some(459),
    // DMSt, page 4
    dmst_index: Some(109.),
    // OLC
    olc_handicap: Some(109.),
    ..SPAN_15M
};

const SPAN_18M: PresetConfiguration = PresetConfiguration {
    id: "18m",
    name: Some("18 m"),
    weglide_id: Some(112),
    // Page 1-4 of the three flight manuals
    wing_area: Some(m2(11.4)),
    // DMSt, page 2
    dmst_index: Some(114.),
    // OLC
    olc_handicap: Some(114.),
    // LS 8-s manual, page 2-5, and LS 8-st manual, page 2-7. The LS 8-st
    // and the LS 8-e have this limit only with the 5-inch wheel. It is 525 kg
    // with the 4-inch wheel.
    max_takeoff_mass: Some(kg(575.)),
    ..base(POLAR_18M)
};

/// Adds the values that the LS 8 and the LS 8-b share.
const fn ls_8(
    configuration: PresetConfiguration,
    stall_speed: f64,
    water_tanks: &'static [WaterTank],
) -> PresetConfiguration {
    PresetConfiguration {
        // LS 8 manual, page 2-5
        max_takeoff_mass: Some(kg(525.)),
        water_tanks: Some(water_tanks),
        // LS 8 manual, page 5-3
        stall_speed: Some(StallSpeed {
            speed: kmh(stall_speed),
            mass: Some(kg(384.)),
        }),
        // LS 8 manual, page 2-4
        min_approach_speed: Some(kmh(90.)),
        // LS 8 manual, page 2-3
        vra: Some(kmh(190.)),
        va: Some(kmh(190.)),
        max_aerotow_speed: Some(kmh(190.)),
        ..configuration
    }
}

/// Adds the values that the LS 8-s, the LS 8-sb, and the LS 8-st share. The
/// page numbers are valid for the LS 8-s manual and the LS 8-st manual.
const fn ls_8_s(
    configuration: PresetConfiguration,
    stall_speed: f64,
    water_tanks: &'static [WaterTank],
) -> PresetConfiguration {
    PresetConfiguration {
        water_tanks: Some(water_tanks),
        // Page 5-4
        stall_speed: Some(StallSpeed {
            speed: kmh(stall_speed),
            mass: Some(kg(375.)),
        }),
        // Page 2-4
        min_approach_speed: Some(kmh(95.)),
        // Page 2-3
        vra: Some(kmh(195.)),
        va: Some(kmh(195.)),
        max_aerotow_speed: Some(kmh(195.)),
        ..configuration
    }
}

/// The integral wing tanks of all variants except the oldest LS 8.
///
/// - Capacity: LS 8 manual, page 4-14, LS 8-s manual, page 4-18, and LS 8-st
///   manual, page 2-8
/// - Dump time of all tanks: LS 8 manual, page 4-21, LS 8-s manual, page 4-26,
///   and LS 8-st manual, page 4-41
/// - Arm: G14CE, page 2, for the LS 8-a and the LS 8-18. The tanks of the other
///   variants have the same capacity.
const WING: WaterTank = WaterTank {
    name: "Wing",
    capacity: liters(190.),
    dump_time: Some(seconds(180)),
    arm: Some(mm(195.)),
};

/// LS 8 manual, page 2-6.
///
/// This is the tail tank without the battery box. Other versions have 3.8 to
/// 4.1 L with the battery box, or an integral tank of 12 L. The oldest LS 8 has
/// water bags of 100 or 150 L in the wing.
const LS_8_TANKS: &[WaterTank] = &[WING, tail(5.5)];

/// The LS 8-b, LS 8-sb, and LS 8-st. Page 2-6 of the LS 8 manual and the
/// LS 8-s manual, and page 2-8 of the LS 8-st manual.
const TANKS_7_5: &[WaterTank] = &[WING, tail(7.5)];

/// LS 8-s manual, page 2-6. Pages 4-18 and 4-19 exchange the capacities of the
/// LS 8-s and the LS 8-sb.
const LS_8_S_TANKS: &[WaterTank] = &[WING, tail(12.)];

/// The dump time has the same source as the time of the wing tanks. Arm: LS 8
/// manual, page 6-4, LS 8-s manual and LS 8-st manual, page 6-5.
const fn tail(capacity: f64) -> WaterTank {
    WaterTank {
        name: "Tail",
        capacity: liters(capacity),
        dump_time: Some(seconds(180)),
        arm: Some(mm(4230.)),
    }
}

/// The loading of all variants with a flight manual.
///
/// The arms of the pilot and the baggage come from G14CE, page 2, for the LS 8-a and
/// the LS 8-18. The fuselages of the other variants have the same length (EASA.A.047,
/// pages 4, 9, 14, 19, 25, 29, and 35).
const LOADING: Preset = Preset {
    // The middle of the printed range, which is -495 to -580 mm
    seats: Some(Seats::One {
        arm: Some(mm(-(495. + 580.) / 2.)),
    }),
    baggage_arm: Some(mm(200.)),
    // LS 8 manual, page 6-4, LS 8-s manual and LS 8-st manual, page 6-5. These
    // are the possible positions of a battery. The fin battery of the LS 8 needs
    // the tail tank with the battery box.
    removable_equipment: &[
        Equipment {
            name: "Front battery",
            mass: kg(2.7),
            arm: Some(mm(-1060.)),
        },
        Equipment {
            name: "Baggage battery",
            mass: kg(3.),
            arm: Some(mm(150.)),
        },
        Equipment {
            name: "Fin battery",
            mass: kg(2.7),
            arm: Some(mm(4430.)),
        },
    ],
    // The same pages. LS 8 manual and LS 8-s manual, page 2-9, and LS 8-st
    // manual, page 2-11, permit three weights.
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(3. * 2.5),
        piece_mass: Some(kg(2.5)),
        arm: Some(mm(-1650.)),
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

/// The limits of the LS 8-e. The flight manual was not available. EASA.A.047,
/// pages 41 and 42, gives the same wing areas, masses, speeds, and center of
/// gravity limits as the manual of the LS 8-st.
///
/// The other values come from the LS 8-st, because both have the same wing:
/// polar, stall speed, approach speed, airbrake speed, altitude for the constant
/// V<sub>NE</sub>, and water tanks. An article in aerokurier 11/2019 also gives
/// 190 L and 7.5 L for the LS 8-e.
const fn ls_8_e(configuration: PresetConfiguration, stall_speed: f64) -> PresetConfiguration {
    ls_8_s(configuration, stall_speed, TANKS_7_5)
}

/// Keeps only the values of a regular variant that the jet retrofit does not
/// change. The retracted engine does not change the aerodynamics.
///
/// The OLC list does not contain the LS 8 Jet.
const fn jet(configuration: PresetConfiguration, weglide_id: u32) -> PresetConfiguration {
    PresetConfiguration {
        id: configuration.id,
        name: configuration.name,
        weglide_id: Some(weglide_id),
        wing_area: configuration.wing_area,
        dmst_index: configuration.dmst_index,
        stall_speed: configuration.stall_speed,
        flaps: configuration.flaps,
        ..PresetConfiguration::with_polar(configuration.polar)
    }
}

pub(crate) const FAMILY: Family = Family {
    name: "LS 8",
    presets: &[
        Preset {
            id: "ls-8",
            name: "LS 8",
            alternative_names: &["LS 8-a", "LS 8-18"],
            typical_empty_mass: Some(kg(270.)),
            configurations: &[
                ls_8(SPAN_15M, 69., LS_8_TANKS),
                ls_8(SPAN_15M_NEO, 69., LS_8_TANKS),
                ls_8(SPAN_18M, 66., LS_8_TANKS),
            ],
            ..LOADING
        },
        Preset {
            id: "ls-8-b",
            name: "LS 8-b",
            typical_empty_mass: Some(kg(270.)),
            configurations: &[
                ls_8(SPAN_15M, 69., TANKS_7_5),
                ls_8(SPAN_15M_NEO, 69., TANKS_7_5),
                ls_8(SPAN_18M, 66., TANKS_7_5),
            ],
            ..LOADING
        },
        Preset {
            id: "ls-8-s",
            name: "LS 8-s",
            typical_empty_mass: Some(kg(270.)),
            configurations: &[
                ls_8_s(SPAN_15M, 73., LS_8_S_TANKS),
                ls_8_s(SPAN_15M_NEO, 73., LS_8_S_TANKS),
                ls_8_s(SPAN_18M, 70., LS_8_S_TANKS),
            ],
            ..LOADING
        },
        Preset {
            id: "ls-8-sb",
            name: "LS 8-sb",
            alternative_names: &["LS 8-sc"],
            typical_empty_mass: Some(kg(270.)),
            configurations: &[
                ls_8_s(SPAN_15M, 73., TANKS_7_5),
                ls_8_s(SPAN_15M_NEO, 73., TANKS_7_5),
                ls_8_s(SPAN_18M, 70., TANKS_7_5),
            ],
            ..LOADING
        },
        Preset {
            id: "ls-8-st",
            name: "LS 8-st",
            alternative_names: &["LS 8-t", "LS 8-tc", "LS 8-18 st", "LS 8-18 T"],
            // The main fuel tank is in the baggage compartment (LS 8-st manual, page
            // 7-16). No source gives the arm of the baggage with this tank.
            baggage_arm: None,
            // LS 8-st manual, page 1-4
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // LS 8-st manual, page 2-5
                capacity: Some(liters(17.)),
                // LS 8-st manual, page 1-4
                consumption_per_hour: Some(liters(10.)),
                // LS 8-st manual, page 6-6
                arm: Some(mm(400.)),
            }),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(460),
                    ..ls_8_s(SPAN_15M, 73., TANKS_7_5)
                },
                PresetConfiguration {
                    weglide_id: Some(611),
                    ..ls_8_s(SPAN_15M_NEO, 73., TANKS_7_5)
                },
                PresetConfiguration {
                    weglide_id: Some(113),
                    ..ls_8_s(SPAN_18M, 70., TANKS_7_5)
                },
            ],
            ..LOADING
        },
        Preset {
            id: "ls-8-e",
            name: "LS 8-e",
            // LS 8-e web page
            typical_empty_mass: Some(kg(340.)),
            // EASA.A.047, page 40. The batteries and trim weights of the other
            // variants are not in the preset, because the motor is in the nose. The
            // arms of the pilot and the baggage are empty, because the fuselage is
            // longer (page 41).
            seats: Some(Seats::One { arm: None }),
            engine: Some(Engine::Sustainer(Drive::Electric)),
            configurations: &[
                // The DMSt list and WeGlide have the LS 8-e with 15 m only with
                // neo winglets.
                PresetConfiguration {
                    weglide_id: None,
                    dmst_index: None,
                    ..ls_8_e(SPAN_15M, 73.)
                },
                PresetConfiguration {
                    weglide_id: Some(461),
                    ..ls_8_e(SPAN_15M_NEO, 73.)
                },
                PresetConfiguration {
                    weglide_id: Some(576),
                    ..ls_8_e(SPAN_18M, 70.)
                },
            ],
            ..Preset::EMPTY
        },
        // A conversion of the LS 8-a or the LS 8-18 (EASA STC 10090600, jet bulletin,
        // pages 1 and 2). The flight manual supplement was not available, so the
        // masses, speed limits, and center of gravity limits are empty. The water
        // tanks are also empty, because the fuel bags are inside them (jet web page).
        Preset {
            id: "ls-8-jet",
            name: "LS 8 Jet",
            seats: LOADING.seats,
            engine: Some(Engine::Sustainer(Drive::Jet)),
            fuel: Some(Fuel {
                // The sources give only approximate values: 30 to 40 L (jet price list)
                // and up to 35 L (jet web page).
                capacity: None,
                // MD-TJ42 web page: 1.15 L/min at full load. The page prints the unit as
                // "l/mi". Full load is limited to 5 minutes (EASA.E.099, page 6). No
                // source gives the consumption at maximum continuous thrust.
                consumption_per_hour: Some(liters(1.15 * 60.)),
                arm: None,
            }),
            configurations: &[
                jet(ls_8(SPAN_15M, 69., LS_8_TANKS), 737),
                jet(ls_8(SPAN_15M_NEO, 69., LS_8_TANKS), 736),
                jet(ls_8(SPAN_18M, 66., LS_8_TANKS), 735),
            ],
            ..Preset::EMPTY
        },
    ],
};
