use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
    WaterTank,
};

// Sources:
//
// - "3T manual": Flight Manual Ventus-3T Sport, April 2018, revision 1, December
//   2019
// - "3M manual": Flight Manual Ventus-3M Performance, March 2019, preliminary
//   edition
// - "3M maintenance manual": Maintenance Manual Ventus-3M Performance, February
//   2021. This edition is for the Ventus-3M neo.
// - "EASA.A.627": Type certificate data sheet EASA.A.627, issue 09, September 2026
// - "Brochure": Schempp-Hirth brochure Ventus, October 2025
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list, retrieved on 2026-12-13, which has no page numbers. It
//   does not contain the 3E.
//
// The certificate names later editions of the flight manuals for the 3T with the
// optional span of 15 m, for the 3T Performance, and for the 3M neo. These
// editions and the manuals of the 3F and the 3E were not available.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// Missing configurations:
//
// - The 3T, 3F, and 3E with 15 m: no source gives a polar for this span. EASA.A.627
//   also does not contain the 3F with 15 m.
// - The 3M with 15 m: only the OLC list contains it. EASA.A.627, page 10, gives only
//   18 m.
// - The Ventus 3 without an engine: no type certificate or manual was available.
//   The DMSt list, the OLC list, and WeGlide contain this variant.

/// The values that all variants share. All variants have a span of 18 m.
///
/// The limits come from EASA.A.627, pages 6 and 7 (3T), 11 (3M), 16 (3F), and 20
/// and 21 (3E). The 3T manual and the 3M manual give the same limits on pages
/// 2.2.1, 2.2.2, and 2.6.1.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    // EASA.A.627, pages 5, 10, 15, and 19
    wing_area: Some(m2(10.84)),
    // DMSt, page 2
    dmst_index: Some(122.),
    max_takeoff_mass: Some(kg(600.)),
    vra: Some(kmh(180.)),
    va: Some(kmh(180.)),
    vne: Some(Vne {
        speed: kmh(280.),
        constant_up_to: None,
        table: &[],
    }),
    max_winch_launch_speed: Some(kmh(150.)),
    max_aerotow_speed: Some(kmh(180.)),
    max_landing_gear_speed: Some(kmh(180.)),
    // No source gives recommended speed ranges.
    flaps: Some(Flaps::Settings {
        reference_mass: None,
        settings: &[
            flap("S1", 280.),
            flap("S", 280.),
            flap("-2", 280.),
            flap("-1", 280.),
            flap("0", 280.),
            flap("+1", 180.),
            flap("+2", 180.),
            flap("L", 150.),
        ],
    }),
    // The previous list contained this polar for the 3T, the 3M, and the 3F. The 3E
    // uses it too, because it has the same span and wing area. The manuals say that
    // the polar is not yet measured (3T manual, page 5.3.2.1, and 3M manual, page
    // 5.3.2.2).
    ..PresetConfiguration::with_polar(Polar::from_coefficients((1.7, -2.98, 1.86), kg(430.)))
};

const fn flap(name: &'static str, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: Some(kmh(max_speed)),
    }
}

/// The limits that the manuals of the 3T and the 3M give in addition to the
/// certificate. The manuals of the other variants were not available.
const WITH_MANUAL: PresetConfiguration = PresetConfiguration {
    // 3T manual and 3M manual, page 2.3.1
    min_approach_speed: Some(kmh(110.)),
    // 3T manual, page 4.5.8.1, and 3M manual, page 4.5.10
    vne: Some(Vne {
        speed: kmh(280.),
        constant_up_to: Some(meters(3000.)),
        table: &[],
    }),
    // 3T manual and 3M manual, page 4.5.3.2
    max_airbrake_speed: Some(kmh(280.)),
    ..BASE
};

/// 3T manual, page 5.2.2.1, and 3M manual, page 5.2.2, with flap +2.
///
/// With the engine retracted, the manuals give setting L only with extended
/// airbrakes. They permit +2 for the landing (3T manual, page 4.5.5.1, and 3M
/// manual, page 4.5.7.1).
const fn stall_speed(speed: f64) -> Option<StallSpeed> {
    Some(StallSpeed {
        speed: kmh(speed),
        mass: Some(kg(600.)),
    })
}

const fn center_of_gravity_limits(forward: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(430.),
    }))
}

/// The first tank of the 3T. The 3M does not have it.
///
/// 3T manual, page 4.5.7.1 (capacity), page 4.5.7.2 (dump time), and page 6.2.4.1
/// (arm). The first position of the dump lever opens only this tank, and the second
/// position opens all tanks.
const WING_INNER: WaterTank = WaterTank {
    name: "Wing inner",
    capacity: liters(46.),
    dump_time: Some(seconds(5 * 60)),
    arm: Some(mm(172.)),
};

// 3T manual, page 4.5.7.1 (capacities), page 4.5.7.2 (dump times), and page 6.2.4.1
// (arms), and 3M manual, pages 4.5.9.1, 4.5.9.2, and 6.2.4. Both manuals give the
// same values. The 3M maintenance manual, page 6.6.2, gives an arm of 375 mm for
// the tips. The presets use the value on which both flight manuals agree.
const WING: WaterTank = WaterTank {
    name: "Wing",
    capacity: liters(106.),
    dump_time: Some(seconds(12 * 60 + 30)),
    arm: Some(mm(194.)),
};
const TIPS: WaterTank = WaterTank {
    name: "Tips",
    capacity: liters(26.),
    dump_time: Some(seconds(12 * 60 + 30)),
    arm: Some(mm(214.)),
};

/// The optional fin tank. 3T manual, page 4.5.7.4 (capacity) and page 4.5.7.5 (dump
/// time), and 3M manual, pages 4.5.9.4 and 4.5.9.5.
const fn tail_tank(arm: Option<f64>) -> WaterTank {
    WaterTank {
        name: "Tail",
        capacity: liters(7.8),
        dump_time: Some(seconds(90)),
        arm: match arm {
            Some(arm) => Some(mm(arm)),
            None => None,
        },
    }
}

/// The tail tank in the Performance fuselage. 3M maintenance manual, page 6.6.2
/// (arm).
const PERFORMANCE_TAIL: WaterTank = tail_tank(Some(4194.));

/// The loading of the variants with the Performance fuselage.
///
/// The values come from the manuals of the 3M. The 3T Performance and the 3E
/// Performance have the same fuselage (EASA.A.627, pages 8 and 22).
const PERFORMANCE_FUSELAGE: Preset = Preset {
    // 3M maintenance manual, page 6.6.2
    seats: Some(Seats::One {
        arm: Some(mm(-580.)),
    }),
    // 3M manual, page 6.2.1
    trim_ballast: Some(trim_ballast(2.)),
    ..Preset::EMPTY
};

/// The holder takes three plates.
const fn trim_ballast(piece_mass: f64) -> TrimBallast {
    TrimBallast {
        name: "Nose",
        max_mass: kg(3. * piece_mass),
        piece_mass: Some(kg(piece_mass)),
        arm: Some(mm(-1800.)),
    }
}

/// Both variants of the 3T have the same engine (EASA.A.627, pages 5 and 8). 3T
/// manual, page 5.3.3.1, in level flight. It is 8 L/h for the sawtooth method.
const TURBO_CONSUMPTION: f64 = 9.5;

/// The propulsion batteries of the 3E. Brochure, page 1 (mass). The aircraft can
/// fly with two, one, or none of them (EASA.A.627, pages 21 and 22).
const PROPULSION_BATTERIES: &[Equipment] = &[
    Equipment {
        name: "Propulsion battery 1",
        mass: kg(25.),
        arm: None,
    },
    Equipment {
        name: "Propulsion battery 2",
        mass: kg(25.),
        arm: None,
    },
];

pub(crate) const FAMILY: Family = Family {
    name: "Ventus 3",
    presets: &[
        Preset {
            id: "ventus-3t",
            name: "Ventus 3T Sport",
            alternative_names: &["Ventus 3", "Ventus 3T", "Ventus 3TS"],
            seats: Some(Seats::One { arm: None }),
            // 3T manual, page 6.2.1.1
            trim_ballast: Some(trim_ballast(2.2)),
            // EASA.A.627, page 5
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // 3T manual, page 2.4.1
                capacity: Some(liters(10.5)),
                consumption_per_hour: Some(liters(TURBO_CONSUMPTION)),
                arm: None,
            }),
            typical_empty_mass: Some(kg(360.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(69),
                // OLC
                olc_handicap: Some(122.),
                water_tanks: Some(&[WING_INNER, WING, TIPS, tail_tank(None)]),
                stall_speed: stall_speed(80.),
                // EASA.A.627, page 7, with the engine. The forward limit is 290 mm without
                // it. The 3T manual, page 2.7.1, swaps the two values, which is probably a
                // mistake: the other variants also have the higher limit with the engine or
                // the batteries.
                center_of_gravity_limits: center_of_gravity_limits(300.),
                ..WITH_MANUAL
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "ventus-3t-performance",
            name: "Ventus 3T Performance",
            alternative_names: &["Ventus 3", "Ventus 3T", "Ventus 3TP"],
            // EASA.A.627, page 5
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // EASA.A.627, page 6, gives 11.6 L. The 3T manual gives the same number as
                // the capacity with the expansion space, so the usable fuel is not known.
                capacity: None,
                consumption_per_hour: Some(liters(TURBO_CONSUMPTION)),
                arm: None,
            }),
            typical_empty_mass: Some(kg(360.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(69),
                // OLC
                olc_handicap: Some(122.),
                // The wing is the same as for the 3T Sport. Only the fuselage is different
                // (EASA.A.627, page 8).
                water_tanks: Some(&[WING_INNER, WING, TIPS, PERFORMANCE_TAIL]),
                // EASA.A.627, page 7, with the engine. The forward limit is 290 mm without
                // it.
                center_of_gravity_limits: center_of_gravity_limits(300.),
                ..BASE
            }],
            ..PERFORMANCE_FUSELAGE
        },
        // This preset is also valid for the 3M neo, which has another version of the
        // engine and the same limits (EASA.A.627, pages 10 and 11).
        Preset {
            id: "ventus-3m",
            name: "Ventus 3M",
            alternative_names: &["Ventus 3", "Ventus 3MP", "Ventus 3M neo"],
            // EASA.A.627, pages 10 and 11
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // 3M manual, page 2.4.2, for the fuselage tank from serial number 31. Two
                // optional wing tanks add 24 L. Serial number 21 has 11 L, and its optional
                // wing tanks add 10 L.
                capacity: Some(liters(12.7)),
                // 3M manual, page 5.3.3.1
                consumption_per_hour: Some(liters(22.5)),
                // 3M maintenance manual, page 6.6.2
                arm: Some(mm(425.)),
            }),
            typical_empty_mass: Some(kg(417.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(68),
                // OLC
                olc_handicap: Some(122.),
                // The fuel in the optional wing tanks counts as water (3M manual, page 6.2.4).
                water_tanks: Some(&[WING, TIPS, PERFORMANCE_TAIL]),
                stall_speed: stall_speed(79.),
                // 3M manual, page 2.7.1, with the engine. The forward limit is 300 mm without
                // it.
                center_of_gravity_limits: center_of_gravity_limits(320.),
                ..WITH_MANUAL
            }],
            ..PERFORMANCE_FUSELAGE
        },
        Preset {
            id: "ventus-3-fes",
            name: "Ventus 3F",
            alternative_names: &["Ventus 3", "Ventus 3 FES", "Ventus 3FS"],
            seats: Some(Seats::One { arm: None }),
            // EASA.A.627, page 15
            engine: Some(Engine::Sustainer(Drive::Electric)),
            typical_empty_mass: Some(kg(360.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(67),
                // OLC
                olc_handicap: Some(122.),
                // EASA.A.627, page 16, with the batteries for the motor. The forward limit is
                // 290 mm without them.
                center_of_gravity_limits: center_of_gravity_limits(300.),
                ..BASE
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "ventus-3e",
            name: "Ventus 3E Sport",
            alternative_names: &["Ventus 3", "Ventus 3E", "Ventus 3ES"],
            // Brochure, page 1, gives 390 kg for 18 m. The value is without the two propulsion
            // batteries of 25 kg. The brochure does not say if its value includes them, but
            // the difference of 90 kg to the pure glider makes this probable.
            typical_empty_mass: Some(kg(340.)),
            seats: Some(Seats::One { arm: None }),
            propulsion_equipment: PROPULSION_BATTERIES,
            // EASA.A.627, page 19
            engine: Some(Engine::SelfLaunch(Drive::Electric)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(660),
                // EASA.A.627, page 21, with two propulsion batteries. The forward limit is
                // 315 mm with one battery and 300 mm without batteries.
                center_of_gravity_limits: center_of_gravity_limits(320.),
                ..BASE
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "ventus-3e-performance",
            name: "Ventus 3E Performance",
            alternative_names: &["Ventus 3", "Ventus 3E"],
            // Brochure, page 1, gives 400 kg for 18 m. The value is without the two propulsion
            // batteries of 25 kg. The brochure does not say if its value includes them, but
            // the difference of 90 kg to the pure glider makes this probable.
            typical_empty_mass: Some(kg(350.)),
            propulsion_equipment: PROPULSION_BATTERIES,
            // EASA.A.627, page 19
            engine: Some(Engine::SelfLaunch(Drive::Electric)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(660),
                // EASA.A.627, page 21, with two propulsion batteries. The forward limit is
                // 316 mm with one battery and 310 mm without batteries.
                center_of_gravity_limits: center_of_gravity_limits(324.),
                ..BASE
            }],
            ..PERFORMANCE_FUSELAGE
        },
    ],
};
