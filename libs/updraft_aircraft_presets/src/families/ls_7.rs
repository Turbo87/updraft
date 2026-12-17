use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Equipment, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "LS 7 manual": Flight Manual LS 7, April 1989, revision 2, February 1991
// - "Maintenance manual": Wartungshandbuch LS 7 and LS 7-WL, December 2009, with
//   the pages of technical note 7017, January 2015. Only the pages up to 7-2 were
//   available.
// - "TN 7008": Technical note 7008, December 1992, conversion of the LS 7 into the
//   LS 7-WL
// - "TN 7016": Technical note 7016, May 2010
// - "TN 7017": Technical note 7017, February 2015, with changed pages of the flight
//   manual LS 7-WL, January 2015
// - "TN 7018": Technical note 7018, June 2021, neo winglets for the LS 7 and the LS
//   7-WL
// - "EASA.A.095": Type certificate data sheet EASA.A.095, issue 13, March 2026
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The LS 7-WL is the LS 7 with removable winglets. It can also fly with standard
// tips (TN 7017, page 4-7 of the flight manual LS 7-WL), so the winglets are a
// configuration. The complete flight manual of the LS 7-WL was not available.

const STANDARD_TIPS: PresetConfiguration = PresetConfiguration {
    id: "default",
    name: Some("Standard tips"),
    weglide_id: Some(472),
    // LS 7 manual, page 1-2
    wing_area: Some(m2(9.73)),
    // DMSt, page 4
    dmst_index: Some(106.),
    // OLC
    olc_handicap: Some(106.),
    // LS 7 manual, page 2-4
    max_takeoff_mass: Some(kg(486.)),
    // LS 7 manual, page 4-6 (capacity) and page 4-7 (10 L in about 12 s). Wing tanks
    // with 100 L are an option. An LS 7-WL has 150 L (maintenance manual, page 1-1).
    water_tanks: Some(&[wing(170., 204), tail(204)]),
    // LS 7 manual, page 5-2
    stall_speed: Some(StallSpeed {
        speed: kmh(62.),
        mass: Some(kg(384.)),
    }),
    // LS 7 manual, page 2-3, without water
    min_approach_speed: Some(kmh(90.)),
    // LS 7 manual, page 2-2
    vra: Some(kmh(190.)),
    va: Some(kmh(190.)),
    max_winch_launch_speed: Some(kmh(140.)),
    max_aerotow_speed: Some(kmh(190.)),
    max_landing_gear_speed: Some(kmh(270.)),
    max_airbrake_speed: Some(kmh(270.)),
    // LS 7 manual, page 2-2. The table has steps up to 3000, 4000, 6000, 8000, and
    // 10000 m. A constant true airspeed above 2000 m repeats the speeds at the upper
    // ends. The markings of the airspeed indicator (page 2-3) use only some of the
    // steps, so they are lower at some altitudes.
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: Some(meters(2000.)),
        table: &[],
    }),
    flaps: Some(Flaps::None),
    // LS 7 manual, page 2-5. The diagram on the same page is narrower. Its forward
    // limit is 250 mm only at 486 kg. It moves back to 276 mm at 327.5 kg and to 400 mm
    // at 280 kg. Its aft limit is 400 mm up to 355 kg, and 347 mm at 486 kg, or 389 mm
    // with the tail tank.
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(250.),
        aft: mm(400.),
    })),
    // LS 7 manual, page 5-2, for the wing loading of 35 kg/m²
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.59)),
            (kmh(130.), mps(0.97)),
            (kmh(170.), mps(1.7)),
        ],
        kg(35. * 9.73),
    ))
};

/// The winglets of the LS 7-WL.
///
/// The LS 7-WL has the same operating limits as the LS 7 (TN 7016, page 1, and
/// EASA.A.095, pages 85 and 89) and the same wing area (EASA.A.095, page 89). No
/// source gives another stall speed, approach speed, or polar, so these values are
/// the ones of the standard tips.
const WINGLETS: PresetConfiguration = PresetConfiguration {
    id: "winglets",
    name: Some("Winglets"),
    weglide_id: Some(473),
    // DMSt, page 4
    dmst_index: Some(107.),
    // OLC
    olc_handicap: Some(106.),
    // Maintenance manual, page 1-1 (capacity). Wing tanks with 100 L are an option.
    //
    // The conversion modifies the water bags of the LS 7 (TN 7008) and shortens their
    // outer end (maintenance manual, page 4-11). The dump time therefore uses the rate
    // of the LS 7.
    water_tanks: Some(&[wing(150., 180), tail(180)]),
    ..STANDARD_TIPS
};

/// The neo winglets of TN 7018.
///
/// The note does not change the maximum takeoff mass or the manual pages with the
/// limits. It gives no other wing area, stall speed, or polar, so these values are
/// the ones of the standard tips.
///
/// The water tanks are the ones of the LS 7-WL. The note reduces the wing tanks of an
/// LS 7 from 170 L to 100 L.
const NEO_WINGLETS: PresetConfiguration = PresetConfiguration {
    id: "neo",
    name: Some("Neo winglets"),
    weglide_id: Some(474),
    // DMSt, page 4
    dmst_index: Some(108.),
    // OLC
    olc_handicap: Some(107.),
    ..WINGLETS
};

const fn wing(capacity: f64, dump_time: u64) -> WaterTank {
    WaterTank {
        name: "Wing",
        capacity: liters(capacity),
        dump_time: Some(seconds(dump_time)),
        arm: None,
    }
}

/// The optional tail tank. LS 7 manual, page 2-4, and maintenance manual, page 1-1.
///
/// The capacity is 4.1 L with a battery box. The manuals give no dump time. They say
/// only that the tail tank must start to dump before the wing tanks, so that the
/// center of gravity does not move back (LS 7 manual, page 4-7). This preset assumes
/// that the tail tank is empty at the latest with the wing tanks.
const fn tail(wing_dump_time: u64) -> WaterTank {
    WaterTank {
        name: "Tail",
        capacity: liters(5.5),
        dump_time: Some(seconds(wing_dump_time)),
        arm: None,
    }
}

pub(crate) const FAMILY: Family = Family {
    name: "LS 7",
    presets: &[Preset {
        id: "ls-7",
        name: "LS 7",
        alternative_names: &["LS 7-WL"],
        // EASA.A.095, pages 84 and 88
        seats: Some(Seats::One { arm: None }),
        // Maintenance manual, page 2-1, which gives the maximum mass. The battery needs
        // a battery box in the fin, which excludes the tail tank with 5.5 L (page 1-1).
        removable_equipment: &[Equipment {
            name: "Fin battery",
            mass: kg(2.6),
            arm: None,
        }],
        // LS 7 manual, pages 2-6 and 4-6. No source gives other weights for the LS 7-WL.
        trim_ballast: Some(TrimBallast {
            name: "Nose",
            max_mass: kg(3. * 2.5),
            piece_mass: Some(kg(2.5)),
            arm: None,
        }),
        engine: Some(Engine::None),
        typical_empty_mass: Some(kg(235.)),
        configurations: &[STANDARD_TIPS, WINGLETS, NEO_WINGLETS],
        ..Preset::EMPTY
    }],
};
