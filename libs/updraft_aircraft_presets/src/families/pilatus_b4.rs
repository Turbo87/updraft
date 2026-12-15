use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
};

// Sources:
//
// - "Manual": Flight Manual and Operating Manual Pilatus B4-PC11, document
//   23-11-00-01473, June 1972, with revision 5 of August 1979. The available copy has
//   only pages 16 and 17 of revision 5. GFA/AD/162 contains all its pages, which are 2, 5,
//   16, 17, and 24 C to 24 E.
// - "A manual": Flughandbuch und Betriebshandbuch Pilatus B4-PC11A, document
//   23-11-00-01574 D, December 1974, with change 1 of August 1979, German edition. It is
//   also the manual of the B4-PC11AF, with supplement 01580 for snap rolls. The
//   supplement and the pages after page 5 were not available.
// - "GFA/AD/162": Airworthiness directive GFA/AD/162, Gliding Federation of Australia,
//   November 1979. It contains the revised pages of August 1979 for the English manuals
//   of the B4-PC11 and the B4-PC11A.
// - "S 43-02": Swiss type certificate data sheet S 43-02, issue 3, November 1979
// - "LBA 266": German type certificate data sheet 266, issue 5, September 1982
// - "G25EU": FAA type certificate data sheet G25EU, revision 3, July 2021
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root.
//
// No available source gives a polar curve with a mass. The manual, page 11, gives only a
// best glide ratio of 35 at 46 kt and a minimum sink rate of 126 ft/min at 40 kt.
//
// The B4 of Rheintalwerke Basten is missing. It is the predecessor of the B4-PC11 and
// has another wing (S 43-02, page 1), a VNE of 225 km/h (LBA 266, page 2), and no known
// polar.

/// The values that all variants share.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    // GFA/AD/162, page 2 of both manuals, and S 43-02, page 3
    wing_area: Some(m2(14.05)),
    // S 43-02, page 4
    max_takeoff_mass: Some(kg(350.)),
    // S 43-02, page 3, describes no water tanks and no flaps.
    water_tanks: Some(&[]),
    flaps: Some(Flaps::None),
    // S 43-02, page 4. The manual, page 10, gives the same speed for the maximum mass.
    stall_speed: Some(StallSpeed {
        speed: kmh(61.),
        mass: Some(kg(350.)),
    }),
    // Manual, page 11. This page of the A manual was not available, but the A and the AF
    // have the same wing and the same stall speed.
    min_approach_speed: Some(kt(46.)),
    // S 43-02, page 4, which gives no altitude
    vne: Some(Vne {
        speed: kmh(240.),
        constant_up_to: None,
        table: &[],
    }),
    max_winch_launch_speed: Some(kmh(130.)),
    max_airbrake_speed: Some(kmh(240.)),
    // S 43-02, page 4, A manual, page 5, and GFA/AD/162, page 5 of both manuals. The older
    // pages of the manual and G25EU, page 1, give 11.0 to 16.5 in, which is 279 to 419 mm.
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(300.),
        aft: mm(440.),
    })),
    ..PresetConfiguration::with_polar(Polar::from_coefficients((2.34, -2.79, 1.56), kg(242.)))
};

/// The B4-PC11, which is certified in the normal category.
const PC11: PresetConfiguration = PresetConfiguration {
    // S 43-02, page 4. It permits the VNE also in turbulent air, so VRA is the start of the
    // yellow arc (manual, page 7).
    vra: Some(kmh(145.)),
    va: Some(kmh(145.)),
    max_aerotow_speed: Some(kmh(145.)),
    ..BASE
};

/// The B4-PC11A and the B4-PC11AF, which are certified in the aerobatic category.
const PC11AF: PresetConfiguration = PresetConfiguration {
    // A manual, page 4, and S 43-02, page 4. Both permit the VNE also in turbulent air, so
    // VRA is the start of the yellow arc (G25EU, page 3). The AF has a limit of 150 km/h for
    // snap rolls (S 43-02, page 4).
    vra: Some(kmh(163.)),
    va: Some(kmh(163.)),
    max_aerotow_speed: Some(kmh(163.)),
    ..BASE
};

const fn fixed_gear(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        weglide_id: Some(195),
        // DMSt, page 6
        dmst_index: Some(86.),
        // OLC
        olc_handicap: Some(86.),
        ..configuration
    }
}

/// Adds the handicaps of the retractable landing gear.
///
/// No source gives a maximum speed for the landing gear.
const fn retractable_gear(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        weglide_id: Some(553),
        // DMSt, page 5
        dmst_index: Some(88.),
        // OLC
        olc_handicap: Some(88.),
        ..configuration
    }
}

/// The loading of all variants.
const LOADING: Preset = Preset {
    // The middle of the adjustable range, which is 20.9 to 24.0 in (G25EU, page 2, and
    // GFA/AD/162, page 24 D of the manual and page 25 of the A manual)
    seats: Some(Seats::One {
        arm: Some(mm(-(20.9 + 24.0) / 2. * 25.4)),
    }),
    // Manual, page 19 (masses), and G25EU, page 2 (arm). The ballast is a plate of 5 lb, a plate of 10 lb,
    // or both with 14 lb. Each mass includes the same bolt of 1 lb.
    trim_ballast: Some(TrimBallast {
        name: "Tail",
        max_mass: lb(14.),
        piece_mass: None,
        arm: Some(mm(143.7 * 25.4)),
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "Pilatus B4",
    // Each variant can have a fixed or a retractable landing gear (S 43-02, page 3). The DMSt
    // list, the OLC list, and WeGlide distinguish the landing gear, but not the variants.
    presets: &[
        Preset {
            id: "pilatus-b4",
            name: "Pilatus B4-PC11 FG",
            alternative_names: &[
                "Pilatus B4",
                "Pilatus B4 FG",
                "Pilatus B4-PC11",
                "Pilatus PC-11",
                "B4",
                "B4-PC11",
            ],
            configurations: &[fixed_gear(PC11)],
            ..LOADING
        },
        Preset {
            id: "pilatus-b4-rg",
            name: "Pilatus B4-PC11 RG",
            alternative_names: &[
                "Pilatus B4",
                "Pilatus B4 RG",
                "Pilatus B4-PC11",
                "Pilatus PC-11",
                "B4",
                "B4-PC11",
            ],
            configurations: &[retractable_gear(PC11)],
            ..LOADING
        },
        // These two presets also cover the B4-PC11A. The AF is an A with a stronger rear
        // fuselage for snap rolls (S 43-02, page 2, and G25EU, page 1).
        Preset {
            id: "pilatus-b4-af",
            name: "Pilatus B4-PC11AF FG",
            alternative_names: &[
                "Pilatus B4",
                "Pilatus B4 FG",
                "Pilatus B4-AF",
                "Pilatus B4-PC11A",
                "Pilatus B4-PC11AF",
                "Pilatus PC-11AF",
                "B4",
                "B4-PC11A",
                "B4-PC11AF",
                "PC-11AF",
            ],
            configurations: &[fixed_gear(PC11AF)],
            ..LOADING
        },
        Preset {
            id: "pilatus-b4-af-rg",
            name: "Pilatus B4-PC11AF RG",
            alternative_names: &[
                "Pilatus B4",
                "Pilatus B4 RG",
                "Pilatus B4-AF",
                "Pilatus B4-PC11A",
                "Pilatus B4-PC11AF",
                "Pilatus PC-11AF",
                "Pilatus PC-11AF RG",
                "B4",
                "B4-PC11A",
                "B4-PC11AF",
                "PC-11AF",
            ],
            configurations: &[retractable_gear(PC11AF)],
            ..LOADING
        },
    ],
};
