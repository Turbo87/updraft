use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, FlapSetting, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "LS 3 manual": Flight Manual LS 3, December 1976, with technical note 3050,
//   July 2001
// - "TN 3002": Technical note 3002, May 1977, with changed pages of the German
//   flight manual LS 3
// - "TN 3010": Technical note 3010, August 1978, flap detent for the LS 3
// - "LS 3-a manual": Flight Manual LS 3-a, June 1978, with technical note 3050,
//   July 2001
// - "French LS 3-a manual": Manuel de vol LS 3-a, edition 1, with technical note
//   3050, July 2001
// - "TN 3017a": Technical note 3017a, March 1980, with changed pages of the German
//   flight manual and maintenance manual LS 3-17 for the Netherlands
// - "TN 3029": Technical note 3029, October 1982, with changed pages of the flight
//   manual LS 3 and its US edition
// - "TN 3033": Technical note 3033, October 1982, holder of the trim weights
// - "TN 3054": Technical note 3054, revision 1, May 2011, with changed pages of the
//   German flight manual LS 3-17
// - "TN 3056": Technical note 3056, February 2026, neo winglets
// - "Johnson report": R. H. Johnson, A Flight Test Evaluation of the LS-3/17,
//   Soaring, June 1980
// - "EASA.A.095": Type certificate data sheet EASA.A.095, issue 13, March 2026
// - "G37EU": FAA type certificate data sheet G37EU for the LS 3 and the LS 3-a,
//   revision 4, February 2023
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The complete flight manual of the LS 3-17 was not available. The page number of
// a page from a technical note is the one of the manual.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The LS 3-a has separate flaps and ailerons, and the LS 3 has flaperons. The
// LS 3-17 is an LS 3-a with removable tips (Johnson report, page 1).
//
// Two aircraft have other limits. They are not in the presets:
//
// - The LS 3/V1 (serial number 454) has 180 km/h for VRA, VA, and the aerotow
//   (EASA.A.095, page 38).
// - The LS 3-a with serial number 3400 has a fixed wing profile (EASA.A.095, page
//   42). The DMSt list, the OLC list, and WeGlide call it "LS 3 Std". No source
//   gives a polar for it.
//
// In the Netherlands, VNE is 260 km/h with 15 m and 240 km/h with 17 m (technical
// notes 3001 and 3008, and TN 3017a, page 1-4). In France, VNE of the LS 3-a is
// 240 km/h without water (French LS 3-a manual, page 2.1).

/// The polar for 15 m and the wing loading of 33 kg/m². French LS 3-a manual, page
/// 4.4. No other manual contains a polar. The LS 3 and the LS 3-17 use it too,
/// because their wings have the same span and the same area.
const POLAR_15M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.61)),
        (kmh(130.), mps(1.00)),
        (kmh(170.), mps(1.87)),
    ],
    kg(33. * 10.5),
);

/// The measured polar for 17 m. Johnson report, page 5, figure 8, for the flap
/// setting 0°. No document of the manufacturer gives a polar for this span.
const POLAR_17M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.57)),
        (kmh(130.), mps(1.13)),
        (kmh(170.), mps(2.35)),
    ],
    lb(755.),
);

/// The geometry and the handicaps of all variants with 15 m.
///
/// Page 3.8 of the LS 3 manual and the LS 3-a manual gives the stall speed without
/// water. It is the upper end of the range from 65 to 70 km/h. The manuals do not
/// give the mass and the flap setting.
const GLIDER_15M: PresetConfiguration = PresetConfiguration {
    id: "15m",
    name: Some("15 m"),
    // EASA.A.095, pages 36, 40, and 45
    wing_area: Some(m2(10.5)),
    // DMSt, page 3
    dmst_index: Some(107.),
    // OLC
    olc_handicap: Some(107.),
    stall_speed: Some(StallSpeed {
        speed: kmh(70.),
        mass: None,
    }),
    ..PresetConfiguration::with_polar(POLAR_15M)
};

/// The limits of all variants with 15 m, without V<sub>NE</sub> and the flaps.
const LIMITS_15M: PresetConfiguration = PresetConfiguration {
    // EASA.A.095, pages 36, 40, and 46
    max_takeoff_mass: Some(kg(472.)),
    // LS 3 manual and LS 3-a manual, page 3.6. The dump time is the upper end of the
    // range from 2 to 3 minutes. Arm: G37EU, page 2.
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(2. * 75.),
        dump_time: Some(seconds(180)),
        arm: Some(mm(250.)),
    }]),
    // LS 3 manual and LS 3-a manual, page 3.9
    min_approach_speed: Some(kmh(90.)),
    // EASA.A.095, pages 36, 40, and 45. The French LS 3-a manual, page 2.1, gives
    // 195 km/h for VRA, VA, and the aerotow.
    vra: Some(kmh(190.)),
    va: Some(kmh(190.)),
    max_winch_launch_speed: Some(kmh(130.)),
    max_aerotow_speed: Some(kmh(190.)),
    max_landing_gear_speed: Some(kmh(270.)),
    // LS 3 manual and LS 3-a manual, page 2.2, and TN 3054, page 2-2. This is the
    // limit for emergencies. The LS 3 manual does not permit it with the flap setting
    // +10°, and the LS 3-a manual permits it only with -7°.
    max_airbrake_speed: Some(kmh(270.)),
    center_of_gravity_limits: CENTER_OF_GRAVITY_LIMITS,
    ..GLIDER_15M
};

/// EASA.A.095, pages 37, 41, and 46.
const CENTER_OF_GRAVITY_LIMITS: Option<CenterOfGravityLimits> =
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(250.),
        aft: mm(400.),
    }));

/// Creates a flap setting without a switch speed.
///
/// The manuals recommend a gradual change from 0° to -7° with increasing speed, and
/// not a range for each setting. They also disagree about the speed for the full
/// -7°: it is 190 km/h on page 3.8 of the LS 3 manual and the LS 3-a manual, and
/// 170 km/h on page 4.2 of the French LS 3-a manual.
const fn flap(name: &'static str, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: Some(kmh(max_speed)),
    }
}

const fn flaps(settings: &'static [FlapSetting]) -> Option<Flaps> {
    Some(Flaps::Settings {
        reference_mass: None,
        settings,
    })
}

const LS_3: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(50),
    // TN 3002, page 1.2. The US edition gives 270 km/h up to 9800 ft, 227 km/h up to
    // 19,700 ft, and 180 km/h up to 32,800 ft (TN 3029, page 1.3).
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: Some(meters(2000.)),
        table: &[
            (meters(3000.), kmh(245.)),
            (meters(4000.), kmh(221.)),
            (meters(6000.), kmh(177.)),
            (meters(8000.), kmh(143.)),
            (meters(10000.), kmh(111.)),
        ],
    }),
    // EASA.A.095, page 36. TN 3010 adds an optional detent for +5°, which has the
    // limit of +10° (LS 3 manual, page 1.2).
    flaps: flaps(&[flap("-7", 270.), flap("0", 270.), flap("+10", 190.)]),
    ..LIMITS_15M
};

const LS_3_A: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(51),
    // LS 3-a manual, page 1.2. The table has steps: 270 km/h up to 9800 ft, 219 km/h
    // up to 19,700 ft, and 173 km/h up to 32,800 ft.
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: Some(feet(9800.)),
        table: &[(feet(19700.), kmh(219.)), (feet(32800.), kmh(173.))],
    }),
    // EASA.A.095, page 40
    flaps: flaps(&[
        flap("-7", 270.),
        flap("0", 270.),
        flap("+5", 190.),
        flap("+10", 190.),
        flap("+20", 160.),
    ]),
    ..LIMITS_15M
};

/// The LS 3-17 with 15 m is an LS 3-a. The water, the stall speed, and the minimum
/// approach speed come from the LS 3-a manual.
const LS_3_17_15M: PresetConfiguration = PresetConfiguration {
    // EASA.A.095, page 45 (speed), and TN 3017a, page 1-4 (altitude). The page for the
    // Netherlands gives 260 km/h up to 2000 m, but its speeds at higher altitudes are
    // the ones for 270 km/h.
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: Some(meters(2000.)),
        table: &[],
    }),
    ..LS_3_A
};

const LS_3_17_17M: PresetConfiguration = PresetConfiguration {
    id: "17m",
    name: Some("17 m"),
    weglide_id: Some(126),
    // DMSt, page 2
    dmst_index: Some(109.),
    // OLC
    olc_handicap: Some(109.),
    // EASA.A.095, page 45
    wing_area: Some(m2(11.22)),
    vra: Some(kmh(160.)),
    va: Some(kmh(160.)),
    max_winch_launch_speed: Some(kmh(130.)),
    max_aerotow_speed: Some(kmh(160.)),
    max_landing_gear_speed: Some(kmh(250.)),
    // EASA.A.095, page 45 (speed), and TN 3017a, page 1-4 (table). The page for the
    // Netherlands gives 240 km/h up to 2000 m.
    vne: Some(Vne {
        speed: kmh(250.),
        constant_up_to: Some(meters(2000.)),
        table: &[
            (meters(3000.), kmh(234.)),
            (meters(4000.), kmh(226.)),
            (meters(6000.), kmh(203.)),
            (meters(8000.), kmh(181.)),
        ],
    }),
    // TN 3054, page 2-2, which permits the airbrakes up to VNE in an emergency
    max_airbrake_speed: Some(kmh(250.)),
    // EASA.A.095, page 45, and TN 3017a, page 1-4, which does not permit negative
    // settings
    flaps: flaps(&[
        flap("0", 250.),
        flap("+5", 160.),
        flap("+10", 160.),
        flap("+20", 160.),
    ]),
    // TN 3017a, page 12-1 of the maintenance manual
    min_approach_speed: Some(kmh(90.)),
    // EASA.A.095, page 46
    max_takeoff_mass: Some(kg(370.)),
    center_of_gravity_limits: CENTER_OF_GRAVITY_LIMITS,
    // EASA.A.095, page 47: no water with 17 m
    water_tanks: Some(&[]),
    ..PresetConfiguration::with_polar(POLAR_17M)
};

/// The original winglets of the LS 3 and the LS 3-a.
///
/// No available source gives the limits, the water, the polar, the wing area, or
/// the stall speed with these winglets. The last three values are the ones of the
/// standard tips. The limits and the water are empty.
const WINGLETS: PresetConfiguration = PresetConfiguration {
    id: "15m-winglets",
    name: Some("15 m winglets"),
    weglide_id: Some(508),
    // DMSt, page 3
    dmst_index: Some(108.),
    // OLC
    olc_handicap: Some(108.),
    ..GLIDER_15M
};

/// Replaces the 15 m tips with the neo winglets.
///
/// EASA.A.095, pages 36, 37, 40, and 41, gives lower values for V<sub>NE</sub>, the
/// landing gear, the flap settings -7° and 0°, and the maximum takeoff mass. The
/// other limits of the certificate stay the same. TN 3056, page 1, gives the water,
/// but no arm for the smaller amount.
///
/// TN 3056 changes the pages with the V<sub>NE</sub> table, the airbrake speed, and
/// the dump time, but the new pages were not available. These values are empty. The
/// polar, the wing area, and the stall speed are the ones of the standard tips,
/// because no available source gives them with neo winglets. The minimum approach
/// speed is on page 3.9 of the manuals, which TN 3056 does not change.
const fn with_neo_winglets(
    configuration: PresetConfiguration,
    flap_settings: &'static [FlapSetting],
) -> PresetConfiguration {
    PresetConfiguration {
        id: "15m-neo",
        name: Some("15 m neo"),
        weglide_id: Some(640),
        // DMSt, page 3
        dmst_index: Some(109.),
        // The OLC list has no entry with neo winglets.
        olc_handicap: None,
        vne: Some(Vne {
            speed: kmh(260.),
            constant_up_to: None,
            table: &[],
        }),
        max_landing_gear_speed: Some(kmh(260.)),
        max_airbrake_speed: None,
        flaps: flaps(flap_settings),
        max_takeoff_mass: Some(kg(450.)),
        water_tanks: Some(
            const {
                &[WaterTank {
                    name: "Wing",
                    capacity: liters(100.),
                    dump_time: None,
                    arm: None,
                }]
            },
        ),
        ..configuration
    }
}

/// The loading of all variants.
///
/// The arms come from G37EU, page 2, which gives the same values for the LS 3 and the
/// LS 3-a. They are also valid for the LS 3-17, which is an LS 3-a with removable tips.
const LOADING: Preset = Preset {
    // The French LS 3-a manual, page 2.2, gives -550 mm for the LS 3-a. No manual gives an
    // arm for the LS 3, so the presets use the sheet for all variants.
    seats: Some(Seats::One {
        arm: Some(mm(-590.)),
    }),
    baggage_arm: Some(mm(200.)),
    // LS 3 manual, page 1.7, LS 3-a manual, page 1.9 (mass of one weight), and French
    // LS 3-a manual, page 2.3 (number of weights). All variants have the same holder
    // (TN 3033).
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(3. * 2.45),
        piece_mass: Some(kg(2.45)),
        arm: Some(mm(-1690.)),
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "LS 3",
    presets: &[
        Preset {
            id: "ls-3",
            name: "LS 3",
            typical_empty_mass: Some(kg(263.)),
            configurations: &[
                LS_3,
                WINGLETS,
                with_neo_winglets(
                    LS_3,
                    &[flap("-7", 260.), flap("0", 260.), flap("+10", 190.)],
                ),
            ],
            ..LOADING
        },
        Preset {
            id: "ls-3-a",
            name: "LS 3-a",
            // LS 3-a manual, page 1.5
            typical_empty_mass: Some(kg(250.)),
            configurations: &[
                LS_3_A,
                WINGLETS,
                with_neo_winglets(
                    LS_3_A,
                    &[
                        flap("-7", 260.),
                        flap("0", 260.),
                        flap("+5", 190.),
                        flap("+10", 190.),
                        flap("+20", 160.),
                    ],
                ),
            ],
            ..LOADING
        },
        Preset {
            id: "ls-3-17",
            name: "LS 3-17",
            typical_empty_mass: Some(kg(243.)),
            configurations: &[LS_3_17_15M, LS_3_17_17M],
            ..LOADING
        },
    ],
};
