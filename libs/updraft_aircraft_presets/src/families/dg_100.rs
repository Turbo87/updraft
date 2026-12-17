use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "G manual": Flight Manual and Service Manual DG-100G ELAN, April 1979, revision
//   13, March 1998
// - "DG-100 pages": pages 4 to 6 of the flight manual DG-100, German edition. The
//   pages are dated October 1975, and technical note 301-1 of March 1976 contains
//   them.
// - "TN 301/7": technical note 301/7, April 1979, about the Club version
// - "Type overview": table of all DG types, DG Flugzeugbau, data until December 2005
// - "G32EU": FAA type certificate data sheet G32EU for the DG-100, July 1976
// - "EASA.A.239": Type certificate data sheet EASA.A.239, issue 11, November 2025
// - "LBA 301": Type certificate data sheet 301 of the LBA for the DG-100 ELAN, issue
//   8, March 1998
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The current flight manual for all variants, December 2009, was not available.
//
// The DG-100 and the DG-100 ELAN have an all-flying tail. The DG-100G and the DG-100G
// ELAN have a fixed stabilizer with an elevator (EASA.A.239, pages 5, 10, 15, and 19).
// The variants of ELAN have the same limits as the other ones. DG-101 is a sales name
// of improved aircraft (type overview, page 2). No document of the manufacturer says
// which tail they have, so the presets use the letter G in the name.
//
// All arms have the same datum: the leading edge of the wing at the root rib.

/// The area of the wing in m², which converts the wing loading to a mass.
const WING_AREA: f64 = 11.;

/// The values that all variants share.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    // G manual and DG-100 pages, page 4
    wing_area: Some(m2(WING_AREA)),
    // G manual, page 14
    min_approach_speed: Some(kmh(95.)),
    // G manual and DG-100 pages, page 6: the start of the yellow arc. Page 4 gives
    // 260 km/h for rough air, which is equal to the VNE.
    vra: Some(kmh(165.)),
    // G manual and DG-100 pages, page 4. The table gives 1 km/h less at 4000 m than
    // the calculation with a constant true airspeed. A DG-100 without the changes of technical
    // note 301-1 has a VNE of 250 km/h (EASA.A.239, pages 6 and 7).
    vne: Some(Vne {
        speed: kmh(260.),
        constant_up_to: Some(meters(2000.)),
        table: &[
            (meters(3000.), kmh(247.)),
            (meters(4000.), kmh(234.)),
            (meters(5000.), kmh(222.)),
            (meters(6000.), kmh(210.)),
        ],
    }),
    va: Some(kmh(165.)),
    max_winch_launch_speed: Some(kmh(130.)),
    max_aerotow_speed: Some(kmh(165.)),
    // G manual, page 4, and G32EU, page 1
    max_landing_gear_speed: Some(kmh(165.)),
    max_airbrake_speed: Some(kmh(260.)),
    flaps: Some(Flaps::None),
    // G manual, diagram 1, for the wing loading of 30.5 kg/m². The measured curve is
    // valid for the DG-100 and the DG-100G.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.65)),
            (kmh(130.), mps(1.22)),
            (kmh(170.), mps(2.36)),
        ],
        kg(30.5 * WING_AREA),
    ))
};

/// The variants with a retractable landing gear and water tanks. The DMSt list, the
/// OLC list, and WeGlide do not distinguish them.
const RETRACTABLE_GEAR: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(267),
    // DMSt, page 5
    dmst_index: Some(100.),
    // OLC
    olc_handicap: Some(100.),
    // G manual and DG-100 pages, page 5, with at least 80 kg of water, and LBA 301,
    // page 3, for the DG-100 ELAN. A DG-100 without the changes of technical note
    // 301-1 has a limit of 385 kg (EASA.A.239, pages 6 and 7).
    max_takeoff_mass: Some(kg(418.)),
    // - Capacity: G manual and DG-100 pages, page 5. Some aircraft have two tanks of
    //   40 L (page 4).
    // - Dump time: the capacity divided by the rate of 1 L/s from the G manual, page
    //   15. The manual does not say if this is the rate of one tank or of both tanks.
    //   The preset uses the longer time.
    // - Arm: G manual, page 5, and G32EU, page 1
    water_tanks: Some(
        const {
            &[WaterTank {
                name: "Wing",
                capacity: liters(2. * 50.),
                dump_time: Some(seconds(100)),
                arm: Some(mm(200.)),
            }]
        },
    ),
    ..BASE
};

/// The stall speed from the type overview, page 1. It is valid for the typical empty
/// mass of the variant and a payload of 90 kg. The manuals give no stall speed.
const fn stall_speed(empty_mass: f64) -> StallSpeed {
    StallSpeed {
        speed: kmh(60.),
        mass: Some(kg(empty_mass + 90.)),
    }
}

/// G manual, page 5, and EASA.A.239, pages 11 and 20
const G_CENTER_OF_GRAVITY_LIMITS: CenterOfGravityLimits =
    CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(220.),
        aft: mm(357.),
    });

/// The loading of all variants.
const LOADING: Preset = Preset {
    // G manual, page 5, and G32EU, page 1, for the minimum mass of 75 kg. The arm is
    // -492 mm for the maximum mass of 117 kg. The sources print both arms without a
    // sign and call 492 mm the most forward position. The seat is in front of the
    // datum, so the sign is negative, and 537 mm is the position further forward.
    seats: Some(Seats::One {
        arm: Some(mm(-537.)),
    }),
    // G manual, page 5, and G32EU, page 1
    baggage_arm: Some(mm(230.)),
    // DG-100 pages, page 5 (piece), and G32EU, page 1 (maximum mass and arm)
    trim_ballast: Some(TrimBallast {
        name: "Cockpit",
        max_mass: kg(6.6),
        piece_mass: Some(kg(2.2)),
        arm: Some(mm(-1171.)),
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "DG-100",
    presets: &[
        Preset {
            id: "dg-100",
            name: "DG-100",
            alternative_names: &["DG-100 ELAN", "DG-101"],
            typical_empty_mass: Some(kg(235.)),
            configurations: &[PresetConfiguration {
                stall_speed: Some(stall_speed(235.)),
                // EASA.A.239, pages 6 and 16. Page 4 of the DG-100 pages gives a
                // forward limit of 199.6 mm, which the certificate rounds.
                center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                    CenterOfGravityRange {
                        forward: mm(200.),
                        aft: mm(365.),
                    },
                )),
                ..RETRACTABLE_GEAR
            }],
            ..LOADING
        },
        Preset {
            id: "dg-100g",
            name: "DG-100G",
            alternative_names: &["DG-100G ELAN", "DG-101G", "DG-101G ELAN"],
            typical_empty_mass: Some(kg(235.)),
            configurations: &[PresetConfiguration {
                stall_speed: Some(stall_speed(230.)),
                center_of_gravity_limits: Some(G_CENTER_OF_GRAVITY_LIMITS),
                ..RETRACTABLE_GEAR
            }],
            ..LOADING
        },
        // TN 301/7 permits the conversion of all variants to a fixed landing gear
        // without water tanks, and back.
        Preset {
            id: "dg-100-club",
            name: "DG-100 Club",
            typical_empty_mass: Some(kg(235.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(143),
                // DMSt, page 5
                dmst_index: Some(98.),
                // OLC
                olc_handicap: Some(98.),
                // TN 301/7, page 1
                max_takeoff_mass: Some(kg(385.)),
                water_tanks: Some(&[]),
                max_landing_gear_speed: None,
                // The value of the DG-100. The conversion has a negligible effect on
                // the mass (TN 301/7, page 2).
                stall_speed: Some(stall_speed(235.)),
                // A converted DG-100 with an all-flying tail has the limits of the
                // DG-100, 200 mm to 365 mm.
                center_of_gravity_limits: Some(G_CENTER_OF_GRAVITY_LIMITS),
                // The polar is too good for the fixed landing gear, because no source
                // gives another curve.
                ..BASE
            }],
            ..LOADING
        },
    ],
};
