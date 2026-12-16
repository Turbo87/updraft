use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "ASW 19 manual": Flight and Operations Manual ASW 19, May 1976, with revisions up
//   to technical note 27, June 1999
// - "B manual": Flight and Operations Manual ASW 19 B, June 1978, with revisions up to
//   technical note 25, October 1996
// - "TN 14": Technical note 14 of Alexander Schleicher for the ASW 19, September 1979,
//   with page 5a of the two manuals. It describes the conversion to the Club Class.
// - "TN 308-26": Technical note 308-26 of FBW-Flugzeugbau, December 1998, German edition,
//   with the changed pages of the two manuals, October 1998. It describes the winglets.
// - "Web page": ASW 19 / ASW 19 B, Alexander Schleicher, retrieved on 2026-12-13
// - "ASW 20 web page": ASW 20 series, Alexander Schleicher, retrieved on 2026-12-13
// - "LBA 308": German type certificate data sheet 308, issue 7, February 1999. The ASW
//   19 and the ASW 19 B have separate sheets with the same page numbers.
// - "G36EU": FAA type certificate data sheet G36EU for the ASW 19 and the ASW 19 B,
//   revision 2, February 2022
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// A page number without the name of a document is valid for the ASW 19 manual and the B
// manual.
//
// The datum of all arms is the leading edge of the wing at the root rib.
//
// No source gives the maximum speed for the landing gear, or the arm of the trim weights
// or the water. The manuals also give no maximum speed for the airbrakes, so this limit
// comes from G36EU.
//
// The ASW 20 has the same fuselage with a changed wing root (ASW 20 web page). The presets
// do not use its arms, because its pilot arm of -592 mm does not agree with the one of the
// ASW 19.
//
// The ASW 19 B-S is not in the presets. It is a single modified aircraft with another
// airfoil (accident report 85108 of the Austrian safety investigation authority).

/// The values that all variants share, with standard tips.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    name: Some("Standard tips"),
    // Web page
    wing_area: Some(m2(WING_AREA)),
    // Page 15, the minimum speed in level flight. Page 16 gives 70 km/h for the first signs
    // of the stall.
    stall_speed: Some(StallSpeed {
        speed: kmh(67.),
        mass: Some(kg(340.)),
    }),
    // Page 6: the start of the yellow arc. The data plate on page 11 gives the VNE for
    // rough air.
    vra: Some(kmh(170.)),
    // Page 6
    va: Some(kmh(170.)),
    max_aerotow_speed: Some(kmh(170.)),
    flaps: Some(Flaps::None),
    // Page 7
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(240.),
        aft: mm(384.),
    })),
    // Web page, curve for the wing loading of 31 kg/m². The manuals contain no polar. The
    // web page gives one wing for the ASW 19 and the B, and the Club differs only in the
    // landing gear and the missing water bags (TN 14, sheets 1 and 2).
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.64)),
            (kmh(130.), mps(1.17)),
            (kmh(170.), mps(2.24)),
        ],
        kg(31. * WING_AREA),
    ))
};

/// The wing area in m², which converts the wing loading to a mass.
const WING_AREA: f64 = 11.;

const ASW_19: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(263),
    // DMSt, page 5
    dmst_index: Some(100.),
    // OLC
    olc_handicap: Some(100.),
    // ASW 19 manual, page 6. An aircraft with technical note 6a uses the B manual.
    max_takeoff_mass: Some(kg(408.)),
    min_approach_speed: Some(kmh(85.)),
    max_winch_launch_speed: Some(kmh(120.)),
    // ASW 19 manual, page 22
    water_tanks: Some(&[wing_tanks(2. * 60.)]),
    // ASW 19 manual, page 5
    vne: vne(250.),
    // G36EU, page 1, which gives 135 kt for the airbrakes and for VNE
    max_airbrake_speed: Some(kmh(250.)),
    ..BASE
};

const ASW_19_B: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(514),
    // DMSt, page 5
    dmst_index: Some(100.),
    // OLC. The list does not distinguish the ASW 19 and the ASW 19 B.
    olc_handicap: Some(100.),
    // B manual, page 6. LBA 308, page 3, gives 120 km/h for the winch launch.
    max_takeoff_mass: Some(kg(454.)),
    min_approach_speed: Some(kmh(90.)),
    max_winch_launch_speed: Some(kmh(125.)),
    // B manual, page 22
    water_tanks: Some(&[wing_tanks(2. * 50.)]),
    // B manual, page 5
    vne: vne(255.),
    // G36EU, page 2, which gives 138 kt for the airbrakes and for VNE
    max_airbrake_speed: Some(kmh(255.)),
    ..BASE
};

/// TN 14 permits the conversion of both variants and does not change their speed limits
/// (sheet 2). This configuration has the limits of the B. A converted ASW 19 has an
/// approach speed of 85 km/h, a limit of 120 km/h for the winch launch, and a limit of
/// 250 km/h for V<sub>NE</sub> and the airbrakes.
const ASW_19_CLUB: PresetConfiguration = PresetConfiguration {
    name: None,
    weglide_id: Some(136),
    // DMSt, page 5
    dmst_index: Some(98.),
    // OLC
    olc_handicap: Some(98.),
    // TN 14, page 5a. Water is not permitted.
    max_takeoff_mass: Some(kg(365.)),
    water_tanks: Some(&[]),
    ..ASW_19_B
};

/// Adds the winglets to a configuration with standard tips.
///
/// TN 308-26 does not change the masses, the speed limits, or the center of gravity
/// limits. It gives no polar or wing area with winglets, so these values are the ones of
/// the standard tips.
const fn winglets(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "winglets",
        name: Some("Winglets"),
        weglide_id: Some(487),
        // DMSt, page 5
        dmst_index: Some(101.),
        // OLC
        olc_handicap: Some(101.),
        // TN 308-26, page 16 of the two manuals: the speeds on page 15 are 3 km/h lower.
        stall_speed: Some(StallSpeed {
            speed: kmh(67. - 3.),
            mass: Some(kg(340.)),
        }),
        ..configuration
    }
}

/// The table on page 5 of the two manuals.
///
/// The manuals have the same speeds from 5000 m, although the speed at low altitude is
/// different.
const fn vne(speed: f64) -> Option<Vne> {
    Some(Vne {
        speed: kmh(speed),
        constant_up_to: Some(meters(3000.)),
        table: const {
            &[
                (meters(5000.), kmh(225.)),
                (meters(7000.), kmh(200.)),
                (meters(9000.), kmh(180.)),
                (meters(11000.), kmh(155.)),
                (meters(13000.), kmh(135.)),
            ]
        },
    })
}

/// Page 22, with the volume of the tanks. Some water escapes through the ventilation, so
/// the manuals recommend about 3 L less for each wing. The dump time is the upper limit in
/// the manuals.
const fn wing_tanks(capacity: f64) -> WaterTank {
    WaterTank {
        name: "Wing",
        capacity: liters(capacity),
        dump_time: Some(seconds(120)),
        arm: None,
    }
}

/// The loading of all variants.
const LOADING: Preset = Preset {
    // G36EU, pages 1 and 2. The center of gravity diagram on page 33 results in about
    // -562 mm for a pilot of 85 kg, which confirms the arm. TN 14 changes only the
    // landing gear and the water bags, so the arms are also valid for the Club.
    seats: Some(Seats::One {
        arm: Some(mm(-22. * 25.4)),
    }),
    baggage_arm: Some(mm(6. * 25.4)),
    // Page 9. The weights are in front of the rudder pedals.
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(7.),
        piece_mass: Some(kg(1.)),
        arm: None,
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "ASW 19",
    presets: &[
        Preset {
            id: "asw-19",
            name: "ASW 19",
            typical_empty_mass: Some(kg(250.)),
            configurations: &[ASW_19, winglets(ASW_19)],
            ..LOADING
        },
        Preset {
            id: "asw-19-b",
            name: "ASW 19 B",
            typical_empty_mass: Some(kg(250.)),
            configurations: &[ASW_19_B, winglets(ASW_19_B)],
            ..LOADING
        },
        // The Club has a fixed landing gear.
        Preset {
            id: "asw-19-club",
            name: "ASW 19 Club",
            typical_empty_mass: Some(kg(250.)),
            configurations: &[ASW_19_CLUB],
            ..LOADING
        },
    ],
};
