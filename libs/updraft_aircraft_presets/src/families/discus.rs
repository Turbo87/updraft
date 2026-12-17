use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, Flaps, Fuel, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "a/b manual": Flight Manual Discus a and Discus b, December 1984, revision
//   19, November 2013
// - "CS manual": Flight Manual Discus CS, June 1990. The log of revisions in the
//   edition of November 1998 lists no changes to the pages that the comments cite.
// - "French CS manual": Flight Manual Discus CS, French edition 1, May 1992
// - "bT maintenance manual": Maintenance Manual Discus bT, October 1989, revision
//   8, January 2011
// - "EASA.A.049": Type certificate data sheet EASA.A.049, issue 03, February 2017,
//   for the Discus a, b, and CS
// - "EASA.A.050": Type certificate data sheet EASA.A.050, issue 05, March 2023, for
//   the Discus bT and bM
// - "LBA 863": German type certificate data sheet 863, variant Discus bM, issue 2,
//   April 1996
// - "Company page": Page about the Discus bT in the company history on the website of
//   Schempp-Hirth, archived on 2001-07-21
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// A page number without the name of a document is valid for the a/b manual.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The flight manuals of the bT and the bM were not available. The manufacturer
// can convert a Discus b into a bT (EASA.A.050, page 9), so the bT uses the values
// of the Discus b for the parts that the engine does not change. The bM has the
// span, the wing area, and the length of the fuselage of the Discus b
// (EASA.A.049, page 12, and EASA.A.050, page 13). It uses the polar, the stall
// speed, the airbrake speed, the water tanks, and the arm of the pilot of the
// Discus b.
//
// Only the French CS manual gives a landing gear speed. The value is missing for
// the a, bT, and bM, because no source says that their landing gear is the same.

/// The values that all variants share.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    name: Some("Standard tips"),
    // Page 4, and EASA.A.050, pages 5 and 13
    wing_area: Some(m2(10.58)),
    // OLC
    olc_handicap: Some(107.),
    // Page 45 (capacity and dump time of the wing tanks), page 22 (arm of the wing
    // tanks), page 3 (capacity of the fin tank), and page 47b (dump time of the fin
    // tank). The dump times are the upper ends of the ranges from 4 to 5 minutes and
    // from 2 to 2.5 minutes. The fin tank is an option, except in the CS. No source
    // gives its arm.
    water_tanks: Some(&[
        WaterTank {
            name: "Wing",
            capacity: liters(184.),
            dump_time: Some(seconds(300)),
            arm: Some(mm(203.)),
        },
        WaterTank {
            name: "Tail",
            capacity: liters(6.5),
            dump_time: Some(seconds(150)),
            arm: None,
        },
    ]),
    // Page 60. Page 40 gives 58 to 60 km/h at 313 and 333 kg. These speeds are too low
    // for the 83 km/h at 525 kg on the same page.
    stall_speed: Some(StallSpeed {
        speed: kmh(69.),
        mass: Some(kg(350.)),
    }),
    // Page 19, and EASA.A.050, pages 6, 7, 13, and 14
    vne: Some(Vne {
        speed: kmh(250.),
        constant_up_to: None,
        table: &[],
    }),
    max_winch_launch_speed: Some(kmh(150.)),
    max_aerotow_speed: Some(kmh(180.)),
    // Page 43
    max_airbrake_speed: Some(kmh(250.)),
    flaps: Some(Flaps::None),
    // Page 23, and EASA.A.050, page 7. The bM has another forward limit.
    center_of_gravity_limits: center_of_gravity_limits(260.),
    // Diagram after page 60, for the wing loading of 32.5 kg/m². The curve becomes
    // much steeper above 160 km/h, so the third point is not at 170 km/h.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.62)),
            (kmh(130.), mps(1.01)),
            (kmh(160.), mps(1.62)),
        ],
        kg(32.5 * 10.58),
    ))
};

const fn center_of_gravity_limits(forward: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(400.),
    }))
}

/// V<sub>NE</sub> by altitude. Page 19.
const VNE: Option<Vne> = Some(Vne {
    speed: kmh(250.),
    constant_up_to: Some(meters(4000.)),
    table: &[
        (meters(5000.), kmh(243.)),
        (meters(6000.), kmh(230.)),
        (meters(7000.), kmh(217.)),
        (meters(8000.), kmh(205.)),
        (meters(9000.), kmh(193.)),
        (meters(10000.), kmh(182.)),
        (meters(12000.), kmh(158.)),
    ],
});

/// The values that the Discus a and the Discus b share.
const A_B: PresetConfiguration = PresetConfiguration {
    // Page 20. The limit is 500 kg for aircraft with the release hook S 72, which are
    // the serial numbers 1 to 3 (EASA.A.049, pages 5, 6, 8, 12, 13, and 15).
    max_takeoff_mass: Some(kg(525.)),
    // Page 18
    min_approach_speed: Some(kmh(115.)),
    // Page 19
    vra: Some(kmh(200.)),
    va: Some(kmh(200.)),
    vne: VNE,
    ..BASE
};

/// The values that the Discus bT and the Discus bM share. EASA.A.050, pages 6, 7,
/// 13, and 14.
///
/// No source gives the minimum approach speed of these variants. The speed of the
/// Discus a and b is for their higher maximum mass.
const BT_BM: PresetConfiguration = PresetConfiguration {
    // DMSt, page 4
    dmst_index: Some(106.),
    // The limit is 525 kg without the engine.
    max_takeoff_mass: Some(kg(450.)),
    vra: Some(kmh(180.)),
    va: Some(kmh(180.)),
    ..BASE
};

/// Adds the winglets to a configuration with standard tips.
///
/// The winglets do not change the span, the wing area, or the limits (a/b manual,
/// pages 4 and 19 to 23, EASA.A.049, pages 8 and 15, and EASA.A.050, pages 9 and 16). No
/// source gives a polar or a stall speed with winglets, so these values are the
/// ones of the standard tips.
const fn winglets(
    configuration: PresetConfiguration,
    weglide_id: u32,
    dmst_index: f64,
) -> PresetConfiguration {
    PresetConfiguration {
        id: "winglets",
        name: Some("Winglets"),
        weglide_id: Some(weglide_id),
        // DMSt, page 4
        dmst_index: Some(dmst_index),
        // OLC. The Discus a uses the entry "Discus WL".
        olc_handicap: Some(108.),
        ..configuration
    }
}

const DISCUS_A: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(467),
    // DMSt, page 4
    dmst_index: Some(107.),
    ..A_B
};

const DISCUS_B: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(468),
    // French CS manual, page 2.2
    max_landing_gear_speed: Some(kmh(250.)),
    // DMSt, page 4
    dmst_index: Some(106.),
    ..A_B
};

const DISCUS_BT: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(470),
    vne: VNE,
    ..BT_BM
};

const DISCUS_BM: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(469),
    // EASA.A.050, page 14, with the engine. The forward limit is 260 mm without it.
    center_of_gravity_limits: center_of_gravity_limits(314.),
    ..BT_BM
};

/// The seat of all variants. Page 21.
const SEATS: Option<Seats> = Some(Seats::One {
    arm: Some(mm(-450.)),
});

/// Page 21
const fn trim_ballast(arm: f64) -> Option<TrimBallast> {
    Some(TrimBallast {
        name: "Nose",
        max_mass: kg(3. * 2.2),
        piece_mass: Some(kg(2.2)),
        arm: Some(mm(arm)),
    })
}

pub(crate) const FAMILY: Family = Family {
    name: "Discus",
    presets: &[
        Preset {
            id: "discus-a",
            name: "Discus a",
            alternative_names: &["Discus"],
            seats: SEATS,
            // Page 22
            baggage_arm: Some(mm(500.)),
            trim_ballast: trim_ballast(-1600.),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(227.)),
            configurations: &[DISCUS_A, winglets(DISCUS_A, 500, 108.)],
            ..Preset::EMPTY
        },
        // The Discus CS is the Discus b from the Czech factory. The CS manual has the
        // same limits, tanks, and arms.
        Preset {
            id: "discus-b",
            name: "Discus b",
            alternative_names: &["Discus CS", "Discus"],
            seats: SEATS,
            // Page 22
            baggage_arm: Some(mm(880.)),
            trim_ballast: trim_ballast(-1715.),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(227.)),
            configurations: &[DISCUS_B, winglets(DISCUS_B, 501, 107.)],
            ..Preset::EMPTY
        },
        // The arm of the baggage is missing, because the engine is at this position
        // (bT maintenance manual, page 6.8.2).
        Preset {
            id: "discus-bt",
            name: "Discus bT",
            alternative_names: &["Discus T", "Discus"],
            // Company page
            typical_empty_mass: Some(kg(275.)),
            seats: SEATS,
            // The bT maintenance manual, page 8.2, gives the same effect of one to three
            // plates on the minimum seat load as the a/b manual.
            trim_ballast: trim_ballast(-1715.),
            // EASA.A.050, page 3
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            // bT maintenance manual, page 8.4.1, for the fixed lower tank. No source
            // gives its arm. The removable upper tank is an option with an arm of
            // 335 mm (page 6.8.2). Both tanks together have 31 L (page 6.6).
            // Aircraft without the lower tank (technical note 863-2) have only the tank
            // of 16 L with 1.1 L of unusable fuel (EASA.A.050, page 6).
            fuel: Some(Fuel {
                capacity: Some(liters(14.5)),
                consumption_per_hour: None,
                arm: None,
            }),
            configurations: &[DISCUS_BT, winglets(DISCUS_BT, 503, 107.)],
            ..Preset::EMPTY
        },
        // No source gives the arm of the baggage or the trim ballast of the bM.
        Preset {
            id: "discus-bm",
            name: "Discus bM",
            alternative_names: &["Discus"],
            seats: SEATS,
            // LBA 863, page 2 (self-launch), and EASA.A.050, page 13
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            // EASA.A.050, page 13, for the fuselage tank. An optional tank in the right
            // wing has 15.5 L.
            fuel: Some(Fuel {
                capacity: Some(liters(13.5 - 1.)),
                consumption_per_hour: None,
                arm: None,
            }),
            configurations: &[DISCUS_BM, winglets(DISCUS_BM, 502, 107.)],
            ..Preset::EMPTY
        },
    ],
};
