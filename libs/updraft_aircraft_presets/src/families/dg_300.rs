use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "DG-300 manual": Flight Manual DG-300 ELAN, May 1984, revision 11, August
//   2020. It is also valid for the DG-300. Revision 12 of November 2024 was not
//   available.
// - "ACRO manual": Flight Manual DG-300 ELAN ACRO, May 1992, revision 1, October
//   1995
// - "Club manual": Flight Manual DG-300 Club ELAN, October 1987, German edition.
//   Only the pages that revision 4 of April 2007 changes were available.
// - "Club ACRO manual": Flight Manual DG-300 Club ELAN ACRO, May 1992, revision
//   1, October 1995, with the changed pages of revision 2, April 2007
// - "Maintenance manual": Maintenance Manual DG-300 for all variants, December
//   2009, revision 1, August 2020. Later revisions were not available.
// - "DG-303 leaflet": DG-303 ELAN, AMS-Flight, file of March 2001. The
//   leaflet has no date and no page numbers, so the page numbers count the pages.
// - "French DG-400 manual": Manuel de vol DG 400, edition 1, with the pages of
//   technical note 826/24, August 1991
// - "EASA.A.239": Type certificate data sheet EASA.A.239, issue 11, November 2025
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// Technical note 359/24 of April 2007 reduces the limits of all variants and all
// serial numbers. Aircraft can have the initial limits again after an optional
// inspection of the spar caps. The presets have the reduced limits. The initial
// limits are (DG-300 manual, pages 10 to 12, and EASA.A.239, pages 37 to 57):
//
// - Maximum mass: 525 kg, or 500 kg for the Club variants with a retractable
//   landing gear and the DG-300 with the serial numbers 3E1 to 3E6
// - V<sub>NE</sub>: 270 km/h up to 2000 m, 256 km/h at 3000 m, and the same
//   speeds as now from 4000 m
// - V<sub>RA</sub>, V<sub>A</sub>, aerotow, and landing gear: 200 km/h
//
// The ACRO variants differ from the other variants only in the aerobatic category,
// which technical note 359/24 removes. With the initial limits, the maximum mass
// in this category is 370 kg and V<sub>A</sub> is 178 km/h.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The family has no preset for these entries of other lists:
//
// - The DG-303 Club. The DG-303 leaflet gives no polar curve for it. The curve of
//   the DG-303 is not valid, because the Club has other turbulators and a lower
//   glide ratio (pages 2 and 3).
// - The "DG 300G WL" of the DMSt list and WeGlide. No manual or type certificate
//   describes this variant.

/// The values that all variants share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        // DG-300 manual and Club manual, page 4, Club ACRO manual, page 4, and DG-303
        // leaflet, page 3
        wing_area: Some(m2(WING_AREA)),
        // DG-300 manual, page 12, Club manual, page 12, Club ACRO manual, page 13, and
        // maintenance manual, page 8.12, for all variants
        max_takeoff_mass: Some(kg(450.)),
        // DG-300 manual, page 22, and Club ACRO manual, page 24
        stall_speed: Some(StallSpeed {
            speed: kmh(65.),
            mass: Some(kg(32. * WING_AREA)),
        }),
        // Page 9 of the DG-300 manual, the Club manual, and the Club ACRO manual
        min_approach_speed: Some(kmh(90.)),
        // DG-300 manual and Club manual, page 11, and Club ACRO manual, page 12. The
        // table gives higher speeds than a constant true airspeed above 3000 m.
        vne: Some(Vne {
            speed: kmh(250.),
            constant_up_to: Some(meters(3000.)),
            table: const {
                &[
                    (meters(4000.), kmh(243.)),
                    (meters(5000.), kmh(230.)),
                    (meters(6000.), kmh(218.)),
                ]
            },
        }),
        vra: Some(kmh(175.)),
        va: Some(kmh(175.)),
        max_winch_launch_speed: Some(kmh(130.)),
        max_aerotow_speed: Some(kmh(175.)),
        max_landing_gear_speed: Some(kmh(175.)),
        flaps: Some(Flaps::None),
        // DG-300 manual and Club manual, page 12, and Club ACRO manual, page 13
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(160.),
            aft: mm(325.),
        })),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The wing area in m², which converts the wing loadings to masses.
const WING_AREA: f64 = 10.27;

/// The standard tips. The DMSt list, the OLC list, and WeGlide do not distinguish
/// the DG-300 and the Club variants with a retractable landing gear.
const fn standard_tips(polar: Polar, water_tanks: &'static [WaterTank]) -> PresetConfiguration {
    PresetConfiguration {
        name: Some("Standard tips"),
        weglide_id: Some(481),
        // DMSt, page 4
        dmst_index: Some(104.),
        // OLC
        olc_handicap: Some(104.),
        water_tanks: Some(water_tanks),
        ..base(polar)
    }
}

/// Adds the winglets of technical note 359/17.
///
/// They do not change the limits (DG-300 manual and Club ACRO manual, page 7.3).
/// The same page says that they increase the best glide ratio by approximately two
/// points, but the manuals give no polar curve and no stall speed for them. These
/// values are therefore the ones of the standard tips.
const fn winglets(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "winglets",
        name: Some("Winglets"),
        weglide_id: Some(476),
        // DMSt, page 4
        dmst_index: Some(105.),
        // OLC
        olc_handicap: Some(105.),
        ..configuration
    }
}

/// DG-300 manual, page 31, for the wing loading of 32 kg/m². The ACRO manual has
/// the same curve on page 40.
const DG_300_POLAR: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.63)),
        (kmh(130.), mps(1.06)),
        (kmh(170.), mps(2.11)),
    ],
    kg(32. * WING_AREA),
);

/// DG-303 leaflet, page 3, for the wing loading of 31 kg/m² with winglets.
const DG_303_POLAR: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.56)),
        (kmh(130.), mps(1.05)),
        (kmh(170.), mps(2.28)),
    ],
    kg(31. * WING_AREA),
);

/// Club ACRO manual, page 40, for the wing loading of 32.6 kg/m². The curve was
/// measured with a retracted landing gear. Its sink rate increases steeply above
/// 150 km/h, so the calculated curve is up to 0.08 m/s too high at 150 km/h.
const CLUB_POLAR: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.62)),
        (kmh(130.), mps(1.12)),
        (kmh(170.), mps(2.3)),
    ],
    kg(32.6 * WING_AREA),
);

/// DG-300 manual, page 13. Two smaller bags of 65 L are also possible.
const DG_300_TANKS: &[WaterTank] = &[wing(2. * 95., 158), TAIL];

/// DG-303 leaflet, page 3. Wing tanks of 190 L are an option.
const DG_303_TANKS: &[WaterTank] = &[wing(130., 108), TAIL];

/// Club ACRO manual, page 14. The tanks are an option. Page 4 of the same manual
/// gives 190 kg in the edition of April 2007, but 130 kg in the edition of May 1992.
///
/// Club manual, page 4, and EASA.A.239, pages 45 and 55, also mention a fin tank.
/// It is not in the list, because the loading instructions in the Club ACRO manual
/// do not contain it, and maintenance manual, page 1.10, describes it only for the
/// other variants.
const CLUB_TANKS: &[WaterTank] = &[wing(2. * 65., 108)];

/// - Dump time: the capacity divided by the rate of 0.6 L/s for each of the two
///   tanks, from the DG-300 manual, page 25, and the Club ACRO manual, page 32.
///   These manuals do not say if this is the rate of one tank or of both tanks. The
///   French DG-400 manual, page 4.11, gives the same rate for each tank.
/// - Arm: maintenance manual, page 5.2
const fn wing(capacity: f64, dump_time: u64) -> WaterTank {
    WaterTank {
        name: "Wing",
        capacity: liters(capacity),
        dump_time: Some(seconds(dump_time)),
        arm: Some(mm(160.)),
    }
}

/// The optional fin tank, which the pilot must dump before the wing tanks.
///
/// - Capacity: DG-300 manual, page 5
/// - Dump time: the upper limit from the maintenance manual, page 1.10
/// - Arm: maintenance manual, page 5.2
const TAIL: WaterTank = WaterTank {
    name: "Tail",
    capacity: liters(5.5),
    dump_time: Some(seconds(120)),
    arm: Some(mm(4180.)),
};

/// The loading of all variants.
const LOADING: Preset = Preset {
    // Maintenance manual, page 5.2, for a pilot of 70 kg. The manual says that the
    // pilot sits at least this distance in front of the datum. It gives no value for
    // another mass.
    seats: Some(Seats::One {
        arm: Some(mm(-549.)),
    }),
    // Maintenance manual, page 5.2
    baggage_arm: Some(mm(140.)),
    // DG-300 manual, page 13, and Club ACRO manual, page 14. The box for three
    // weights is an option. It is beside the instrument console. The mass is the
    // minimum mass of a weight. The manuals give no arm.
    trim_ballast: Some(TrimBallast {
        name: "Cockpit",
        max_mass: kg(3. * 2.16),
        piece_mass: Some(kg(2.16)),
        arm: None,
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

const DG_300: PresetConfiguration = standard_tips(DG_300_POLAR, DG_300_TANKS);
const CLUB: PresetConfiguration = standard_tips(CLUB_POLAR, CLUB_TANKS);

pub(crate) const FAMILY: Family = Family {
    name: "DG-300",
    presets: &[
        Preset {
            id: "dg-300",
            name: "DG-300",
            alternative_names: &["DG-300 ELAN", "DG-300 ELAN ACRO"],
            typical_empty_mass: Some(kg(245.)),
            configurations: &[DG_300, winglets(DG_300)],
            ..LOADING
        },
        // A DG-300 with a modified wing section. Winglets are standard equipment
        // (DG-303 leaflet, page 2). EASA.A.239 does not distinguish it from the
        // DG-300, and the leaflet gives the initial limits of the DG-300. The limits
        // and the arms are therefore the ones of the DG-300.
        Preset {
            id: "dg-303",
            name: "DG-303",
            alternative_names: &["DG-303 ELAN", "DG-303 ELAN ACRO"],
            typical_empty_mass: Some(kg(245.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(477),
                // DMSt, page 4
                dmst_index: Some(105.),
                // OLC
                olc_handicap: Some(105.),
                water_tanks: Some(DG_303_TANKS),
                // DG-303 leaflet, page 3
                stall_speed: Some(StallSpeed {
                    speed: kmh(65.),
                    mass: Some(kg(320.)),
                }),
                ..base(DG_303_POLAR)
            }],
            ..LOADING
        },
        Preset {
            id: "dg-300-club",
            name: "DG-300 Club",
            alternative_names: &["DG-300 Club ELAN", "DG-300 Club ELAN ACRO"],
            typical_empty_mass: Some(kg(245.)),
            configurations: &[CLUB, winglets(CLUB)],
            ..LOADING
        },
        // The Club variants with a fixed landing gear. The manual permits the
        // conversion to a retractable landing gear and back, with a check by an
        // inspector (Club ACRO manual, page 18).
        Preset {
            id: "dg-300-club-fg",
            name: "DG-300 Club FG",
            alternative_names: &["DG-300 Club ELAN", "DG-300 Club ELAN ACRO"],
            // The DMSt list and WeGlide do not have the fixed landing gear with
            // winglets.
            typical_empty_mass: Some(kg(245.)),
            configurations: &[PresetConfiguration {
                name: None,
                weglide_id: Some(258),
                // DMSt, page 5
                dmst_index: Some(102.),
                // OLC
                olc_handicap: Some(102.),
                // Club ACRO manual, page 13. The Club manual gives 450 kg on page 12,
                // but this is a misprint. Its page 4 and EASA.A.239, page 46, also give
                // 385 kg.
                max_takeoff_mass: Some(kg(385.)),
                max_landing_gear_speed: None,
                // The polar is too good for the fixed landing gear, because no source
                // gives another curve.
                ..CLUB
            }],
            ..LOADING
        },
    ],
};
