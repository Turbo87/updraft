use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
    WaterTank,
};

// Sources:
//
// - "Manual": JS1 Revelation Flight Manual, JS1-A/B and JS1-C, 1A-5.04.10,
//   issue 4, May 2016, without revisions
// - "Jet supplement": JS1 Jet Sustainer Flight Manual Supplement, 1A-5.04.50,
//   issue 1, April 2016
// - "TN.JS-016": Jonker Sailplanes Technical Note TN.JS-016, Jet Sustainer
//   Installation, September 2012
// - "EASA.A.616": Type certificate data sheet EASA.A.616, issue 06, July 2023
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The JS1-A and the JS1-B have only the span of 18 m. The manual gives them the
// same limits. The DMSt list and WeGlide do not distinguish them from the JS1-C
// with 18 m.
//
// The JS-MD 1C is the JS1-C with the EASA certificate of June 2017. Its flight
// manual MD01-AFM-00-001 was not available. Some speed limits of EASA.A.616 are
// lower than the limits of the manual. The JS1-C presets use the lower limits,
// because they are valid for the newer aircraft.

/// The glide polars for the wing loading of 36 kg/m². Manual, page 5-7 (18 m)
/// and page 5-8 (21 m). The curves start at 100 km/h. The manual has one diagram
/// with 18 m for all variants, and it gives the wing area of the JS1-B.
const POLAR_18M: Polar = Polar::from_points(
    [
        (kmh(100.), mps(0.55)),
        (kmh(140.), mps(0.89)),
        (kmh(180.), mps(1.65)),
    ],
    kg(36. * 11.25),
);
const POLAR_21M: Polar = Polar::from_points(
    [
        (kmh(100.), mps(0.48)),
        (kmh(140.), mps(0.86)),
        (kmh(180.), mps(1.63)),
    ],
    kg(36. * 12.25),
);

/// The switch speeds are for the flight without water. The manual does not give
/// the mass.
const fn flaps(settings: &'static [FlapSetting]) -> Option<Flaps> {
    Some(Flaps::Settings {
        reference_mass: None,
        settings,
    })
}

const fn flap(name: &'static str, switch_speed: Option<f64>, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: match switch_speed {
            Some(speed) => Some(kmh(speed)),
            None => None,
        },
        max_speed: Some(kmh(max_speed)),
    }
}

/// Manual, page 2-3 (maximum speeds) and page 4-20 (switch speeds).
const JS1_AB_FLAPS: &[FlapSetting] = &[
    flap("1", Some(180.), 290.),
    flap("2", Some(120.), 290.),
    flap("3", Some(110.), 240.),
    flap("4", Some(90.), 170.),
    flap("5", None, 170.),
    flap("L", None, 160.),
];

/// EASA.A.616, page 6 (maximum speeds), and manual, page 4-20 (switch speeds).
/// The manual gives 170 km/h for the settings 4 and 5, and 290 km/h for the
/// settings 1 and 2 with 18 m (page 2-3).
const JS1_C_FLAPS: &[FlapSetting] = &[
    flap("1", Some(180.), 270.),
    flap("2", Some(120.), 270.),
    flap("3", Some(110.), 230.),
    flap("4", Some(90.), 165.),
    flap("5", None, 165.),
    flap("L", None, 160.),
];

// Manual, page 4-25 (capacities), page 2-16 (dump time for all water), and
// page 6-4 (arms). The arm of the wing tank is valid for a full tank (page 6-5).
//
// Page 6-10 gives an arm of 4630 mm for the tail tank. This is the arm of the
// trim tank. The example on page 6-6 uses 4570 mm.
//
// Optional fuselage tanks for 42 L are not in the list. They are only for the
// span of 21 m, and only for aircraft without a jet.
const WING: WaterTank = WaterTank {
    name: "Wing",
    capacity: liters(2. * 90.),
    dump_time: Some(seconds(300)),
    arm: Some(mm(200.)),
};
const TIPS: WaterTank = WaterTank {
    name: "Tips",
    capacity: liters(2. * 17.),
    dump_time: Some(seconds(300)),
    arm: Some(mm(480.)),
};
const TAIL: WaterTank = WaterTank {
    name: "Tail",
    capacity: liters(7.5),
    dump_time: Some(seconds(300)),
    arm: Some(mm(4570.)),
};
const TRIM: WaterTank = WaterTank {
    name: "Trim",
    capacity: liters(4.5),
    dump_time: None,
    arm: Some(mm(4630.)),
};

const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

/// The values that all variants and spans share. They are also valid for the
/// jet, because the jet supplement does not change them.
const fn js1(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // Manual, page 2-4
        min_approach_speed: Some(kmh(101.)),
        // Manual, page 2-2
        vra: Some(kmh(203.)),
        va: Some(kmh(203.)),
        max_aerotow_speed: Some(kmh(180.)),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The values that all variants share with the span of 18 m.
const SPAN_18M: PresetConfiguration = PresetConfiguration {
    // DMSt, page 2
    dmst_index: Some(121.),
    // OLC
    olc_handicap: Some(121.),
    // Manual, page 2-6
    max_takeoff_mass: Some(kg(600.)),
    water_tanks: Some(&[WING, TAIL, TRIM]),
    // Manual, page 5-3, flap L, with the forward center of gravity. The speed with
    // the middle center of gravity is 71 km/h. The page names only the JS1-B and
    // the JS1-C.
    stall_speed: Some(StallSpeed {
        speed: kmh(78.),
        mass: Some(kg(430.)),
    }),
    // Manual, page 2-2
    max_winch_launch_speed: Some(kmh(150.)),
    // Manual, page 2-7
    center_of_gravity_limits: center_of_gravity_limits(244., 375.),
    ..js1(POLAR_18M)
};

const JS1_AB: PresetConfiguration = PresetConfiguration {
    id: "default",
    // Manual, page 1-4
    wing_area: Some(m2(11.25)),
    // Manual, page 2-2
    max_landing_gear_speed: Some(kmh(200.)),
    // Manual, page 4-31
    vne: Some(Vne {
        speed: kmh(290.),
        constant_up_to: Some(feet(10_000.)),
        table: &[
            (feet(15_000.), kmh(269.)),
            (feet(20_000.), kmh(248.)),
            (feet(25_000.), kmh(227.)),
            (feet(30_000.), kmh(206.)),
        ],
    }),
    // Manual, page 2-17, for emergencies
    max_airbrake_speed: Some(kmh(290.)),
    flaps: flaps(JS1_AB_FLAPS),
    ..SPAN_18M
};

/// EASA.A.616, page 6. The manual gives 290 km/h with 18 m (page 2-2).
///
/// The certificate does not give the V<sub>NE</sub> at high altitudes. The table
/// is the one for 21 m in the manual (page 4-31), because it starts with the same
/// speed. It is an assumption for 18 m. The manual gives higher speeds there, but
/// they start with 290 km/h.
const JS1_C_VNE: Vne = Vne {
    speed: kmh(270.),
    constant_up_to: Some(feet(10_000.)),
    table: &[
        (feet(15_000.), kmh(250.)),
        (feet(20_000.), kmh(231.)),
        (feet(25_000.), kmh(211.)),
        (feet(30_000.), kmh(192.)),
    ],
};

const JS1_C_18M: PresetConfiguration = PresetConfiguration {
    id: "18m",
    name: Some("18 m"),
    // Manual, page 1-4. EASA.A.616 gives 11.83 m² (page 5), but M&D Flugzeugbau, the
    // holder of the certificate, also gives 11.19 m² on its website.
    wing_area: Some(m2(11.19)),
    // EASA.A.616, page 6. The manual gives 200 km/h (page 2-2).
    max_landing_gear_speed: Some(kmh(180.)),
    vne: Some(JS1_C_VNE),
    // The manual permits the airbrakes up to VNE in emergencies (page 2-17).
    max_airbrake_speed: Some(kmh(270.)),
    flaps: flaps(JS1_C_FLAPS),
    ..SPAN_18M
};

const JS1_C_21M: PresetConfiguration = PresetConfiguration {
    id: "21m",
    name: Some("21 m"),
    // Manual, page 1-4. EASA.A.616 gives 13.16 m² (page 5), but M&D Flugzeugbau
    // also gives 12.25 m² on its website.
    wing_area: Some(m2(12.25)),
    // DMSt, page 1
    dmst_index: Some(126.),
    // OLC
    olc_handicap: Some(126.),
    // Manual, page 2-6. The limit for a winch launch is 600 kg.
    max_takeoff_mass: Some(kg(720.)),
    water_tanks: Some(&[WING, TIPS, TAIL, TRIM]),
    // Manual, page 5-4, flap L, with the forward center of gravity. The speed of
    // 70 km/h at 500 kg is too low in comparison with the speed at 720 kg.
    stall_speed: Some(StallSpeed {
        speed: kmh(87.),
        mass: Some(kg(720.)),
    }),
    // Manual, page 2-2
    max_winch_launch_speed: Some(kmh(140.)),
    // EASA.A.616, page 6. The manual gives 200 km/h (page 2-2).
    max_landing_gear_speed: Some(kmh(180.)),
    vne: Some(JS1_C_VNE),
    // The manual permits the airbrakes up to VNE in emergencies (page 2-17).
    max_airbrake_speed: Some(kmh(270.)),
    flaps: flaps(JS1_C_FLAPS),
    // Manual, page 2-7
    center_of_gravity_limits: center_of_gravity_limits(269., 375.),
    ..js1(POLAR_21M)
};

/// The loads of all variants. Manual, page 6-4.
const JS1_PRESET: Preset = Preset {
    seats: Some(Seats::One {
        arm: Some(mm(-575.)),
    }),
    baggage_arm: Some(mm(150.)),
    removable_equipment: &[
        Equipment {
            name: "Oxygen bottle",
            mass: kg(2.),
            arm: Some(mm(0.)),
        },
        Equipment {
            name: "Fin battery",
            mass: kg(2.7),
            arm: Some(mm(4520.)),
        },
    ],
    // The ballast is one plate of 7 kg and two plates of 2 kg (page 7-25). Page
    // 6-15 gives an arm of -1800 mm.
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(11.),
        piece_mass: None,
        arm: Some(mm(-1760.)),
    }),
    ..Preset::EMPTY
};

const JET_PRESET: Preset = Preset {
    // EASA.A.616, page 5
    engine: Some(Engine::Sustainer(Drive::Jet)),
    fuel: Some(Fuel {
        // Jet supplement, page 2-7: total minus unusable fuel
        capacity: Some(liters(42. - 0.4)),
        consumption_per_hour: None,
        // Manual, page 6-4: mean of the full top and bottom tanks. Page 6-13 gives
        // arms of 435 and 753 mm.
        arm: Some(mm((8.8 * 451. + 26.4 * 925.) / (8.8 + 26.4))),
    }),
    ..JS1_PRESET
};

pub(crate) const FAMILY: Family = Family {
    name: "JS1",
    presets: &[
        Preset {
            id: "js1-b",
            name: "JS1 A / JS1 B",
            alternative_names: &["JS1 A", "JS1 B", "JS1 Revelation", "JS1", "Jonker JS1"],
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(320.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(61),
                ..JS1_AB
            }],
            ..JS1_PRESET
        },
        // TN.JS-016 names only the JS1-B and the JS1-C for the jet.
        Preset {
            id: "js1-b-tj",
            name: "JS1 B TJ",
            alternative_names: &["JS1 B Jet", "Jonker JS1 B Jet"],
            configurations: &[PresetConfiguration {
                weglide_id: Some(62),
                ..JS1_AB
            }],
            ..JET_PRESET
        },
        Preset {
            id: "js1-c",
            name: "JS1 C",
            alternative_names: &["JS-MD 1C", "JS1 Revelation", "JS1", "Jonker JS1 C"],
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(320.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(61),
                    ..JS1_C_18M
                },
                PresetConfiguration {
                    weglide_id: Some(398),
                    ..JS1_C_21M
                },
            ],
            ..JS1_PRESET
        },
        Preset {
            id: "js1-c-tj",
            name: "JS1 C TJ",
            alternative_names: &["JS-MD 1C Jet", "JS1 C Jet", "Jonker JS1 C Jet"],
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(62),
                    ..JS1_C_18M
                },
                PresetConfiguration {
                    weglide_id: Some(399),
                    ..JS1_C_21M
                },
            ],
            ..JET_PRESET
        },
    ],
};
