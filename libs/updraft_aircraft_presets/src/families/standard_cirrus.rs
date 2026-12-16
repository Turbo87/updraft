use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Equipment, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "Manual": Flight and Service Manual Standard Cirrus, November 1969, English
//   edition, with changed pages up to September 1995
// - "German manual": the German edition of the manual, with changed pages up to
//   September 1995. Only this copy contains the diagram of the polar.
// - "TN 278-38": the manual pages of technical note 278-38 for the Standard
//   Cirrus, June 2005, about the winglets
// - "B pages": the pages of the Flight Manual Standard Cirrus B that technical
//   note 278-38 changes, June 2005. The other pages were not available.
// - "G manual": Flight and Service Manual Standard Cirrus G, May 1981, German
//   edition
// - "G pages": the pages of the Flight Manual Standard Cirrus G that technical
//   note 278-39 changes, February 2007, English edition
// - "CS manual": Manuel de vol CS 11-75 L, March 1977, with changed pages of
//   November 1977. It has no page numbers. EASA.A.278, page 14, names a newer
//   manual of December 1977, which was not available.
// - "EASA.A.278": Type certificate data sheet EASA.A.278, issue 01, February 2012
// - "EASA.A.603": Type certificate data sheet EASA.A.603, issue 01, January 2023
// - "EASA.SAS.A.097": Specific airworthiness specification EASA.SAS.A.097,
//   issue 19, September 2021
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// Some variants and configurations are missing:
//
// - The B with 16 m: no source gives a polar for this span. Two aircraft of the G
//   also have 16 m (G pages, page 2).
// - The TOP and the B TOP, which have a removable engine above the fuselage
//   (EASA.A.603, pages 67 and 73): their manual was not available, and no source gives a polar
//   with the engine.

/// The values that all variants share.
///
/// The manuals give no altitude for the constant V<sub>NE</sub>.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // EASA.A.278, pages 4, 8, 12, and 16
        wing_area: Some(m2(10.04)),
        // DMSt, page 5
        dmst_index: Some(99.),
        // OLC
        olc_handicap: Some(99.),
        // Manual and G manual, page 8. The available pages of the manuals of the B and
        // the CS 11-75 L give no stall speed, but both have the same wing.
        stall_speed: Some(StallSpeed {
            speed: kmh(62.),
            mass: Some(kg(290.)),
        }),
        // Manual, page 9. G manual, page 9, gives 80 to 100 km/h, and CS manual,
        // section 4 c, gives 80 to 90 km/h. This is the lower end of both ranges. The
        // page of the B was not available.
        min_approach_speed: Some(kmh(80.)),
        // EASA.A.278, pages 5, 9, and 17. The manuals give 220 km/h for rough air,
        // which is equal to the VNE.
        vra: Some(kmh(170.)),
        // Manual, B pages, and G pages, page 3
        va: Some(kmh(170.)),
        vne: Some(Vne {
            speed: kmh(220.),
            constant_up_to: None,
            table: &[],
        }),
        max_winch_launch_speed: Some(kmh(120.)),
        max_aerotow_speed: Some(kmh(150.)),
        max_airbrake_speed: Some(kmh(220.)),
        flaps: Some(Flaps::None),
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(250.),
            aft: mm(400.),
        })),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The polar with 15 m. German manual, diagram in the appendix, curve for 300 kp.
///
/// All variants have the same wing geometry with 15 m, so they share this polar.
const POLAR: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.65)),
        (kmh(130.), mps(1.21)),
        (kmh(170.), mps(2.26)),
    ],
    kg(300.),
);

const STANDARD_CIRRUS: PresetConfiguration = PresetConfiguration {
    id: "default",
    name: Some("Standard tips"),
    weglide_id: Some(134),
    // TN 278-38, page 3. This is the limit of the newer aircraft, with technical note
    // 278-5 of 1972. It is 330 kg for an aircraft without this note.
    max_takeoff_mass: Some(kg(390.)),
    // Manual, page 12a
    water_tanks: Some(WATER_TANKS_60L),
    ..base(POLAR)
};

const STANDARD_CIRRUS_B: PresetConfiguration = PresetConfiguration {
    id: "15m",
    name: Some("15 m"),
    // B pages, page 3. EASA.A.278, page 9, gives this limit only with technical note
    // 278-39, and 330 kg without it.
    max_takeoff_mass: Some(kg(390.)),
    // B pages, page 12a. No source gives the arm of these larger tanks.
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(2. * 40.),
        dump_time: None,
        arm: None,
    }]),
    ..STANDARD_CIRRUS
};

const STANDARD_CIRRUS_B_WINGLETS: PresetConfiguration = PresetConfiguration {
    id: "15m-winglets",
    name: Some("15 m winglets"),
    // B pages, page 3. EASA.A.278, page 9, gives no higher limit for the winglets
    // with technical note 278-39.
    ..winglets(STANDARD_CIRRUS_B, 330.)
};

const STANDARD_CIRRUS_G: PresetConfiguration = PresetConfiguration {
    // G pages, page 3
    max_takeoff_mass: Some(kg(390.)),
    // G manual and G pages, page 3. EASA.A.278, page 17, gives 250 to 400 mm.
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(280.),
        aft: mm(420.),
    })),
    ..STANDARD_CIRRUS
};

const CS_11_75_L: PresetConfiguration = PresetConfiguration {
    // CS manual, section 2 d
    max_takeoff_mass: Some(kg(390.)),
    // The CS manual describes water tanks, but does not give their capacity.
    water_tanks: None,
    // CS manual, section 2 b, which also gives the same VNE and airbrake
    // speed as the other manuals. Section 2 e gives the same center of gravity limits.
    va: Some(kmh(169.)),
    max_landing_gear_speed: Some(kmh(220.)),
    // EASA.A.278, page 12. CS manual, section 2 b, gives 169 km/h for aerotow, but the
    // certificate refers to a newer manual.
    vra: Some(kmh(169.)),
    max_winch_launch_speed: Some(kmh(120.)),
    max_aerotow_speed: Some(kmh(150.)),
    ..STANDARD_CIRRUS
};

/// Adds the winglets of technical note 278-38 to a configuration with 15 m.
///
/// The changed pages of the manuals give a lower mass for the winglets, but the
/// same speeds and center of gravity limits. No source gives a polar or a stall
/// speed with winglets, so these values are the ones of the standard tips.
///
/// Water is not permitted with winglets (B pages, page 12a, and EASA.A.278, page
/// 13, for the CS 11-75 L). The other variants have the same winglets, and their
/// mass limit with winglets is the limit without water.
const fn winglets(
    configuration: PresetConfiguration,
    max_takeoff_mass: f64,
) -> PresetConfiguration {
    PresetConfiguration {
        id: "winglets",
        name: Some("Winglets"),
        weglide_id: Some(277),
        // DMSt, page 5
        dmst_index: Some(100.),
        // OLC
        olc_handicap: Some(100.),
        max_takeoff_mass: Some(kg(max_takeoff_mass)),
        water_tanks: Some(&[]),
        ..configuration
    }
}

/// The tanks of the Standard Cirrus and the G, with 30 L in each wing.
///
/// Capacity: Manual and G manual, page 12a. Only the G manual gives the arm. Both
/// variants have the same tanks in the nose of the wing.
const WATER_TANKS_60L: &[WaterTank] = &[WaterTank {
    name: "Wing",
    capacity: liters(2. * 30.),
    dump_time: None,
    arm: Some(mm(200.)),
}];

/// The loading of all variants.
const LOADING: Preset = Preset {
    // Manual, page 15, G pages, page 15, and CS manual, section 2 e. The B has the
    // same cockpit, because technical note 278-31 changes only the span (B pages,
    // page 2).
    seats: Some(Seats::One {
        arm: Some(mm(-440.)),
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "Standard Cirrus",
    presets: &[
        Preset {
            id: "standard-cirrus",
            name: "Standard Cirrus",
            alternative_names: &["Std. Cirrus", "Cirrus Std.", "Cirrus 75"],
            typical_empty_mass: Some(kg(215.)),
            configurations: &[
                STANDARD_CIRRUS,
                // TN 278-38, page 3. The limit is 350 kg with technical note 278-39
                // (EASA.A.278, page 5).
                winglets(STANDARD_CIRRUS, 330.),
            ],
            ..LOADING
        },
        Preset {
            id: "standard-cirrus-b",
            name: "Standard Cirrus B",
            alternative_names: &["Std. Cirrus B"],
            typical_empty_mass: Some(kg(215.)),
            configurations: &[STANDARD_CIRRUS_B, STANDARD_CIRRUS_B_WINGLETS],
            ..LOADING
        },
        // This preset also covers the G/81 and the 75-VTC of VTC and Jastreb.
        // EASA.SAS.A.097, pages 3 and 4, names the G manual for both and gives the same
        // limits as EASA.A.278 for the standard tips. It does not mention winglets.
        // Some of these aircraft have an all-moving tail.
        Preset {
            id: "standard-cirrus-g",
            name: "Standard Cirrus G",
            alternative_names: &[
                "Std. Cirrus G",
                "Standard Cirrus G/81",
                "Standard Cirrus 75-VTC",
            ],
            typical_empty_mass: Some(kg(215.)),
            configurations: &[
                STANDARD_CIRRUS_G,
                // EASA.A.278, page 17. The limit is 350 kg with technical note 278-39
                // (G pages, page 3).
                winglets(STANDARD_CIRRUS_G, 330.),
            ],
            ..LOADING
        },
        Preset {
            id: "standard-cirrus-cs-11-75-l",
            name: "Standard Cirrus CS 11-75 L",
            alternative_names: &["CS 11-75 L"],
            // CS manual, section 2 e
            removable_equipment: &[Equipment {
                name: "Oxygen bottle",
                mass: kg(7.35),
                arm: Some(mm(1000.)),
            }],
            trim_ballast: Some(TrimBallast {
                name: "Nose",
                max_mass: kg(3. * 2.3),
                piece_mass: Some(kg(2.3)),
                arm: Some(mm(-1600.)),
            }),
            typical_empty_mass: Some(kg(215.)),
            configurations: &[
                CS_11_75_L,
                // EASA.A.278, page 13. The limit is 350 kg with technical note 278-39.
                winglets(CS_11_75_L, 345.),
            ],
            ..LOADING
        },
    ],
};
