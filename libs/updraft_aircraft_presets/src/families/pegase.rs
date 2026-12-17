use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Equipment, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "101 manual": Flight Manual Centrair 101, 101P, 101A, 101AP, edition 3,
//   revision 5, approved on 10 January 2005
// - "B manual": Manuel de vol Centrair 101 D, B, BC, edition 3, revision 3,
//   approved on 10 January 2005
// - "DGAC 171": Fiche de navigabilité No 171, edition 7, May 1993, attached to
//   EASA.SAS.A.100, issue 1, August 2009
// - "AD 93-145(A)": DGAC airworthiness directive 93-145(A) R1
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The DMSt list, the OLC list, and WeGlide have only one entry for all variants.
//
// The 101 AP is a 101 A with removable tips for winglets, and the 101 P is a 101
// with the same tips. They have the limits of the 101 A and the 101 when they fly
// without winglets (101 manual, pages 2.2 and 2.4), so they are not separate
// presets. The winglets are a configuration, although the DMSt list and WeGlide
// do not distinguish them, because they have another VNE and another polar.
//
// The 101 B, 101 BC, and 101 D have one preset, because the B manual gives the
// same values of the preset format for them. They differ in the maximum mass of
// the non-lifting parts (page 2.2) and in the size of the water tanks (page 1.1).
// The BC and the D have another airfoil than the B (page 7.1), but the manual has
// only one polar.
//
// The manuals do not say how VNE decreases with altitude, and give no dump time.
//
// All arms have the same datum: the leading edge of the wing, 20 mm outboard of
// the root rib (101 manual, page 2.5, and B manual, page 6.1).

/// The values that all variants share.
const fn base(polar: Polar, vne: f64) -> PresetConfiguration {
    PresetConfiguration {
        weglide_id: Some(259),
        // 101 manual and B manual, page 7.1
        wing_area: Some(m2(10.5)),
        // DMSt, page 5
        dmst_index: Some(102.),
        // OLC
        olc_handicap: Some(102.),
        // 101 manual, page 2.2, and B manual, page 2.1
        vne: Some(Vne {
            speed: kmh(vne),
            constant_up_to: None,
            table: &[],
        }),
        max_winch_launch_speed: Some(kmh(120.)),
        max_aerotow_speed: Some(kmh(170.)),
        // 101 manual, page 2.9, and B manual, page 3.1 (airbrakes permitted up to
        // VNE)
        max_airbrake_speed: Some(kmh(vne)),
        // 101 manual, page 2.3, and B manual, page 2.1, without water. Aircraft
        // before serial number 101A0433 can have the old marking at 90 km/h.
        min_approach_speed: Some(kmh(97.)),
        flaps: Some(Flaps::None),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The values that the 101 A and the 101 share, with and without winglets.
const fn pegase_101(polar: Polar, vne: f64) -> PresetConfiguration {
    PresetConfiguration {
        // 101 manual, page 2.4
        max_takeoff_mass: Some(kg(455.)),
        // 101 manual, page 5.2. The manual gives no other speed with winglets.
        stall_speed: Some(StallSpeed {
            speed: kmh(80.),
            mass: Some(kg(455.)),
        }),
        // 101 manual, page 2.2. These two limits and the limit for the aerotow are
        // 163 km/h for the serial numbers 101001 to 101039 and 101041 without the
        // major modification 101-02 (AD 93-145(A)).
        vra: Some(kmh(170.)),
        va: Some(kmh(170.)),
        // 101 manual, page 2.5
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(230.),
            aft: mm(375.),
        })),
        water_tanks: Some(
            const {
                &[WaterTank {
                    name: "Wing",
                    // 101 manual, page 4.9. The water system is optional (page 2.4).
                    capacity: liters(120.),
                    dump_time: None,
                    // 101 manual, page 6.5
                    arm: Some(mm(150.)),
                }]
            },
        ),
        ..base(polar, vne)
    }
}

/// The polar curves for 455 kg, with and without winglets. 101 manual, page 5.4.
///
/// This is a mass with water. Page 5.3 has a curve for 330 kg, without water and
/// without winglets. The presets do not use it, because it does not agree with the
/// other curves. At 330 kg and 130 km/h, it gives a sink rate of 1.2 m/s. The curve
/// of page 5.4 gives 1.05 m/s when it is scaled to this mass, and the curve of the
/// B manual gives 1.09 m/s.
///
/// The English translation gives 445 kg for page 5.4. The French original gives
/// 455 kg, which agrees with the wing loading of 43.3 kg/m².
const POLAR: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.71)),
        (kmh(130.), mps(0.89)),
        (kmh(170.), mps(1.62)),
    ],
    kg(455.),
);
const POLAR_WINGLETS: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.6)),
        (kmh(130.), mps(0.88)),
        (kmh(170.), mps(1.66)),
    ],
    kg(455.),
);

const PEGASE_101: PresetConfiguration = PresetConfiguration {
    id: "default",
    name: Some("Standard tips"),
    ..pegase_101(POLAR, 250.)
};

/// The winglets of the 101 P and the 101 AP.
const PEGASE_101_WINGLETS: PresetConfiguration = PresetConfiguration {
    id: "winglets",
    name: Some("Winglets"),
    ..pegase_101(POLAR_WINGLETS, 220.)
};

/// 101 manual, page 2.2. The limit for the landing gear is valid only for the
/// variants with a retractable gear.
const fn retractable_gear(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        max_landing_gear_speed: Some(kmh(170.)),
        ..configuration
    }
}

// 101 manual, page 6.7, and B manual, pages 6.2 and 6.5. The battery is in front
// of the spar or behind it.
const FRONT_BATTERY: Equipment = Equipment {
    name: "Front battery",
    mass: kg(3.48),
    arm: Some(mm(150.)),
};
const REAR_BATTERY: Equipment = Equipment {
    name: "Rear battery",
    arm: Some(mm(650.)),
    ..FRONT_BATTERY
};

// 101 manual, page 6.7, and B manual, page 6.5
const OXYGEN: Equipment = Equipment {
    name: "Oxygen equipment",
    mass: kg(4.29),
    arm: Some(mm(200.)),
};

/// The weights are in front of the pedals.
const fn trim_ballast(pieces: f64) -> Option<TrimBallast> {
    Some(TrimBallast {
        name: "Nose",
        max_mass: kg(pieces),
        piece_mass: Some(kg(1.)),
        // 101 manual, page 6.5, and B manual, page 6.2
        arm: Some(mm(-1840.)),
    })
}

/// The loading of all variants.
const LOADING: Preset = Preset {
    // 101 manual, page 6.5, and B manual, page 6.2. The arm is -600 mm without the
    // backrest (B manual).
    seats: Some(Seats::One {
        arm: Some(mm(-650.)),
    }),
    // B manual, page 6.2. The 101 manual gives no arm. The 101 B has the same
    // fuselage, because the drawings of the 101 A define it (DGAC 171, page 7).
    baggage_arm: Some(mm(100.)),
    removable_equipment: &[FRONT_BATTERY, REAR_BATTERY, OXYGEN],
    // 101 manual, page 7.3
    trim_ballast: trim_ballast(7.),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "Pegase",
    presets: &[
        Preset {
            id: "pegase",
            name: "Pegase 101 A",
            alternative_names: &[
                "Pegase",
                "Pegase 90",
                "Pegasus",
                "Centrair 101 A",
                "C101 A",
                "Pegase 101 AP",
                "Centrair 101 AP",
            ],
            typical_empty_mass: Some(kg(251.)),
            configurations: &[
                retractable_gear(PEGASE_101),
                retractable_gear(PEGASE_101_WINGLETS),
            ],
            ..LOADING
        },
        Preset {
            id: "pegase-101",
            name: "Pegase 101",
            alternative_names: &[
                "Pegase",
                "Pegasus",
                "Centrair 101",
                "C101",
                "Pegase 101 P",
                "Centrair 101 P",
            ],
            typical_empty_mass: Some(kg(251.)),
            configurations: &[PEGASE_101, PEGASE_101_WINGLETS],
            ..LOADING
        },
        Preset {
            id: "pegase-101-b",
            name: "Pegase 101 B",
            alternative_names: &[
                "Pegase",
                "Pegasus",
                "Centrair 101 B",
                "Pegase 101 BC",
                "Centrair 101 BC",
                "C101 BC",
                "Pegase 101 D",
                "Centrair 101 D",
            ],
            removable_equipment: &[
                FRONT_BATTERY,
                REAR_BATTERY,
                // B manual, pages 2.1 (maximum mass) and 6.2. The battery is
                // optional.
                Equipment {
                    name: "Fin battery",
                    mass: kg(4.),
                    arm: Some(mm(4250.)),
                },
                OXYGEN,
            ],
            // B manual, page 7.2
            trim_ballast: trim_ballast(8.),
            typical_empty_mass: Some(kg(251.)),
            configurations: &[PresetConfiguration {
                id: "default",
                // B manual, page 2.2
                max_takeoff_mass: Some(kg(505.)),
                // B manual, page 5.2, which gives only the speed at the maximum mass
                stall_speed: Some(StallSpeed {
                    speed: kmh(83.),
                    mass: Some(kg(505.)),
                }),
                // B manual, page 2.1
                vra: Some(kmh(188.)),
                va: Some(kmh(188.)),
                max_landing_gear_speed: Some(kmh(170.)),
                // B manual, page 2.3, corner points of the diagram. The manual has no
                // limits in the text.
                center_of_gravity_limits: Some(CenterOfGravityLimits::ByMass(&[
                    (
                        kg(340.),
                        CenterOfGravityRange {
                            forward: mm(240.),
                            aft: mm(375.),
                        },
                    ),
                    (
                        kg(505.),
                        CenterOfGravityRange {
                            forward: mm(240.),
                            aft: mm(340.),
                        },
                    ),
                ])),
                water_tanks: Some(&[WaterTank {
                    name: "Wing",
                    // B manual, page 1.1. The B and the BC can also have 120 L.
                    capacity: liters(160.),
                    dump_time: None,
                    // B manual, page 6.2
                    arm: Some(mm(150.)),
                }]),
                // B manual, page 5.3, for the wing loading of 339 N/m²
                ..base(
                    Polar::from_points(
                        [
                            (kmh(90.), mps(0.61)),
                            (kmh(130.), mps(1.02)),
                            (kmh(170.), mps(2.01)),
                        ],
                        kg(339. / 9.81 * 10.5),
                    ),
                    250.,
                )
            }],
            ..LOADING
        },
    ],
};
