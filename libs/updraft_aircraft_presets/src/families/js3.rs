use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
    WaterTank,
};

// Sources:
//
// - "Manual": Flight Manual JS-MD 3, MD10-AFM-00-001, issue 00, April 2019
// - "Jet supplement": Flight Manual Supplement JS-MD 3 Jet Sustainer,
//   MD10-AFM-00-002, issue 01, revision 01, November 2021
// - "RES manual": Flight Manual JS-MD 3 RES, MD11-AFM-00-001, issue 01,
//   revision 02, January 2026
// - "RES maintenance manual": Maintenance Manual JS-MD 3 RES,
//   MD11-AMM-00-001, issue 05, March 2026
// - "EASA.A.616": Type certificate data sheet EASA.A.616, issue 06, July 2023
// - "Web page": JS3 Rapture, Jonker Sailplanes, retrieved on 2026-12-17
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-12, which has no page numbers

/// The glide polars. RES manual, page 5-6. All variants have the same spans,
/// wing areas, and flap settings. The manual of the JS3 gives its polar only as
/// a diagram.
const POLAR_15M: Polar = Polar::from_coefficients((0.9847, -1.8498, 1.4745), kg(450.));
const POLAR_18M: Polar = Polar::from_coefficients((0.9233, -1.6595, 1.2658), kg(500.));

/// The flap settings. The manuals of the JS3 and the RES give the switch
/// speeds without a mass. RES maintenance manual, page 11-11, gives the wing
/// loading of 45 kg/m² for the same speeds.
const fn flaps(wing_area: f64, settings: &'static [FlapSetting]) -> Flaps {
    Flaps::Settings {
        reference_mass: Some(kg(45. * wing_area)),
        settings,
    }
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
const FLAPS: &[FlapSetting] = &[
    flap("1", Some(180.), 280.),
    flap("2", Some(120.), 280.),
    flap("3", Some(110.), 230.),
    flap("4", Some(90.), 165.),
    flap("5", None, 165.),
    flap("L", None, 160.),
];

/// RES manual, page 2-3 (maximum speeds) and page 4-19 (switch speeds).
const RES_FLAPS: &[FlapSetting] = &[
    flap("1", Some(180.), 270.),
    flap("2", Some(120.), 270.),
    flap("3", Some(110.), 230.),
    flap("4", Some(90.), 165.),
    flap("5", None, 165.),
    flap("L", None, 160.),
];

/// Manual and RES manual, page 2-8 of both.
const CENTER_OF_GRAVITY_LIMITS_15M: CenterOfGravityLimits = CenterOfGravityLimits::ByMass(&[
    (kg(325.), range(270., 390.)),
    (kg(400.), range(270., 390.)),
    (kg(525.), range(305., 390.)),
]);

/// Manual and RES manual, page 2-8 of both.
const CENTER_OF_GRAVITY_LIMITS_18M: CenterOfGravityLimits = CenterOfGravityLimits::ByMass(&[
    (kg(325.), range(270., 398.)),
    (kg(400.), range(270., 398.)),
    (kg(600.), range(315., 398.)),
]);

const fn range(forward: f64, aft: f64) -> CenterOfGravityRange {
    CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }
}

// Manual, page 4-25 (capacities), page 4-28 (dump time for all water), and
// page 6-5 (arms). The arm of the wing tank is valid for a full tank.
//
// An optional fuselage tank of 35 L with an arm of 894 mm is not in the list
// (page 6-14). Aircraft from serial number 080 have two trim tanks with 5.0 and
// 3.6 kg and arms of 4495 and 4574 mm (pages 6-7 and 6-16).
const WING: WaterTank = WaterTank {
    name: "Wing",
    capacity: liters(2. * 78.),
    dump_time: Some(seconds(300)),
    arm: Some(mm(247.)),
};
const TIPS: WaterTank = WaterTank {
    name: "Tips",
    capacity: liters(2. * 17.),
    dump_time: Some(seconds(300)),
    arm: Some(mm(480.)),
};
/// The manual gives no dump time for this tank, only a minimum rate of 1 L/min (page
/// 4-12). It must be empty before the wing tanks (page 4-29), and its rate is higher
/// than the rate of the wing tanks (page 6-17). Page 4-11 says the opposite, probably
/// about the rates in L/min and not about the share of the capacity.
///
/// The dump time is therefore an upper limit: the 156 L of the wing tanks at their rate
/// of 50 L/min (page 4-28), rounded from 187 s. The rate of the wing tanks decreases
/// when 20 % of the water is left, so their own dump time is longer.
const TAIL: WaterTank = WaterTank {
    name: "Tail",
    capacity: liters(5.8),
    dump_time: Some(seconds(190)),
    arm: Some(mm(4285.)),
};
const TRIM: WaterTank = WaterTank {
    name: "Trim",
    capacity: liters(8.9),
    dump_time: None,
    arm: Some(mm(4510.)),
};

// RES manual, page 4-24 (capacities), page 4-27 (dump time for all water), and
// page 6-6 (arms and the capacity of each trim tank). The tips have the values of
// the JS3.
//
// Wing tanks of 2 × 78 L with an arm of 247 mm are an option.
const RES_WING: WaterTank = WaterTank {
    name: "Wing",
    capacity: liters(2. * 66.),
    dump_time: Some(seconds(300)),
    arm: Some(mm(212.)),
};
/// The tank of the JS3 with another upper limit for the dump time: the 132 L of the wing
/// tanks at their rate of 50 L/min (page 4-27), rounded from 158 s. The RES manual has
/// the same statements about the rates on pages 4-11, 4-12, 4-28, and 6-17.
const RES_TAIL: WaterTank = WaterTank {
    dump_time: Some(seconds(160)),
    ..TAIL
};
const RES_TRIM_TOP: WaterTank = WaterTank {
    name: "Trim top",
    capacity: liters(5.),
    dump_time: None,
    arm: Some(mm(4574.)),
};
const RES_TRIM_BOTTOM: WaterTank = WaterTank {
    name: "Trim bottom",
    capacity: liters(3.9),
    dump_time: None,
    arm: Some(mm(4510.)),
};

/// The values of the JS3 that do not depend on the span. They are also valid
/// for the jet, because the jet supplement does not change them.
const fn js3(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // Manual, page 6-17, "aft 25%". The diagrams of the RES manual, pages 6-10 and
        // 6-11, draw a slightly wider zone.
        center_of_gravity_caution_share: Some(0.25),
        // Manual, page 2-4
        min_approach_speed: Some(kmh(101.)),
        // Manual, page 2-2
        vra: Some(kmh(207.)),
        va: Some(kmh(207.)),
        max_winch_launch_speed: Some(kmh(150.)),
        max_aerotow_speed: Some(kmh(180.)),
        max_landing_gear_speed: Some(kmh(180.)),
        // Manual, page 4-31
        vne: Some(Vne {
            speed: kmh(280.),
            constant_up_to: Some(meters(4500.)),
            table: const {
                &[
                    (meters(6000.), kmh(265.)),
                    (meters(7500.), kmh(243.)),
                    (meters(9000.), kmh(222.)),
                ]
            },
        }),
        // Manual, page 2-18
        max_airbrake_speed: Some(kmh(280.)),
        ..PresetConfiguration::with_polar(polar)
    }
}

const JS3_15M: PresetConfiguration = PresetConfiguration {
    id: "15m",
    name: Some("15 m"),
    // Manual, page 1-4
    wing_area: Some(m2(8.75)),
    // DMSt, page 3
    dmst_index: Some(116.),
    // OLC
    olc_handicap: Some(116.),
    // Manual, page 2-6
    max_takeoff_mass: Some(kg(525.)),
    water_tanks: Some(&[WING, TAIL, TRIM]),
    // Manual, page 5-2, flap L
    stall_speed: Some(StallSpeed {
        speed: kmh(78.),
        mass: Some(kg(415.)),
    }),
    flaps: Some(flaps(8.75, FLAPS)),
    center_of_gravity_limits: Some(CENTER_OF_GRAVITY_LIMITS_15M),
    ..js3(POLAR_15M)
};

const JS3_18M: PresetConfiguration = PresetConfiguration {
    id: "18m",
    name: Some("18 m"),
    // Manual, page 1-4
    wing_area: Some(m2(9.95)),
    // DMSt, page 2
    dmst_index: Some(122.),
    // OLC
    olc_handicap: Some(122.),
    // Manual, page 2-6
    max_takeoff_mass: Some(kg(600.)),
    water_tanks: Some(&[WING, TIPS, TAIL, TRIM]),
    // Manual, page 5-2, flap L
    stall_speed: Some(StallSpeed {
        speed: kmh(74.),
        mass: Some(kg(430.)),
    }),
    flaps: Some(flaps(9.95, FLAPS)),
    center_of_gravity_limits: Some(CENTER_OF_GRAVITY_LIMITS_18M),
    ..js3(POLAR_18M)
};

/// The values of the RES that do not depend on the span.
const fn res(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // RES manual, page 6-16, "aft 25%". The diagrams on pages 6-10 and 6-11 draw a
        // slightly wider zone.
        center_of_gravity_caution_share: Some(0.25),
        // RES manual, page 2-4
        min_approach_speed: Some(kmh(110.)),
        // RES manual, page 2-2
        vra: Some(kmh(195.)),
        va: Some(kmh(195.)),
        max_winch_launch_speed: Some(kmh(150.)),
        max_aerotow_speed: Some(kmh(180.)),
        max_landing_gear_speed: Some(kmh(180.)),
        // RES manual, page 4-30
        vne: Some(Vne {
            speed: kmh(270.),
            constant_up_to: Some(meters(3000.)),
            table: &[],
        }),
        // RES manual, page 2-18
        max_airbrake_speed: Some(kmh(270.)),
        ..PresetConfiguration::with_polar(polar)
    }
}

const JS3_PRESET: Preset = Preset {
    // Manual, page 6-5
    seats: Some(Seats::One {
        arm: Some(mm(-645.)),
    }),
    baggage_arm: Some(mm(150.)),
    removable_equipment: &[OXYGEN_BOTTLE],
    // Page 6-7 gives an arm of -225 mm for aircraft with two trim tanks.
    trim_ballast: Some(TrimBallast {
        name: "Cockpit",
        max_mass: kg(20.),
        piece_mass: None,
        arm: Some(mm(-450.)),
    }),
    ..Preset::EMPTY
};

/// Manual, page 6-5, and RES manual, page 6-6.
const OXYGEN_BOTTLE: Equipment = Equipment {
    name: "Oxygen bottle",
    mass: kg(2.),
    arm: Some(mm(0.)),
};

pub(crate) const FAMILY: Family = Family {
    name: "JS3",
    presets: &[
        Preset {
            id: "js3",
            name: "JS3",
            alternative_names: &["JS-MD 3", "JS3 Rapture", "Jonker JS3"],
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(290.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(2),
                    ..JS3_15M
                },
                PresetConfiguration {
                    weglide_id: Some(63),
                    ..JS3_18M
                },
            ],
            ..JS3_PRESET
        },
        Preset {
            id: "js3-tj",
            name: "JS3 TJ",
            alternative_names: &["JS-MD 3 Jet", "JS3 Jet", "Jonker JS3 Jet"],
            // Web page, for 18 m, without fuel. The Manual, page 1-4, gives 298 kg with
            // the minimum options.
            typical_empty_mass: Some(kg(325.)),
            // EASA.A.616, page 10
            engine: Some(Engine::Sustainer(Drive::Jet)),
            fuel: Some(Fuel {
                // Jet supplement, page 2-2: total minus unusable fuel
                capacity: Some(liters(22.2 - 0.2)),
                consumption_per_hour: None,
                // Manual, page 6-5: mean of the full top and bottom tanks
                arm: Some(mm((6.8 * 500.4 + 15.4 * 852.5) / (6.8 + 15.4))),
            }),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(4),
                    ..JS3_15M
                },
                PresetConfiguration {
                    weglide_id: Some(65),
                    ..JS3_18M
                },
            ],
            ..JS3_PRESET
        },
        Preset {
            id: "js3-res",
            name: "JS3 RES",
            alternative_names: &["JS-MD 3 RES", "Jonker JS3 RES"],
            // RES manual, page 1-4, without the RES batteries. The RES maintenance
            // manual, page 6-3, gives 320 kg.
            typical_empty_mass: Some(kg(330.)),
            // RES manual, page 6-6. The removable cockpit ballast of 20 kg with
            // an arm of -450 mm is not in the preset.
            seats: Some(Seats::One {
                arm: Some(mm(-645.)),
            }),
            baggage_arm: Some(mm(150.)),
            propulsion_equipment: &[
                Equipment {
                    name: "RES battery 1",
                    mass: kg(24.9),
                    arm: Some(mm(879.)),
                },
                Equipment {
                    name: "RES battery 2",
                    mass: kg(24.9),
                    arm: Some(mm(879.)),
                },
            ],
            removable_equipment: &[OXYGEN_BOTTLE],
            trim_ballast: Some(TrimBallast {
                name: "Nose",
                max_mass: kg(12.),
                piece_mass: None,
                arm: Some(mm(-1782.)),
            }),
            // EASA.A.616, page 18. A self-launch needs two batteries and the span
            // of 18 m (RES manual, page 2-13).
            engine: Some(Engine::SelfLaunch(Drive::Electric)),
            fuel: None,
            configurations: &[
                PresetConfiguration {
                    id: "15m",
                    name: Some("15 m"),
                    weglide_id: Some(3),
                    // RES manual, page 1-4
                    wing_area: Some(m2(8.75)),
                    // DMSt, page 3
                    dmst_index: Some(116.),
                    // OLC
                    olc_handicap: Some(116.),
                    // RES manual, page 2-6, with zero or one RES battery. The
                    // manual does not permit two batteries with this span.
                    max_takeoff_mass: Some(kg(525.)),
                    water_tanks: Some(&[RES_WING, RES_TAIL, RES_TRIM_TOP, RES_TRIM_BOTTOM]),
                    // RES manual, page 5-2, flap L
                    stall_speed: Some(StallSpeed {
                        speed: kmh(78.),
                        mass: Some(kg(415.)),
                    }),
                    flaps: Some(flaps(8.75, RES_FLAPS)),
                    center_of_gravity_limits: Some(CENTER_OF_GRAVITY_LIMITS_15M),
                    ..res(POLAR_15M)
                },
                PresetConfiguration {
                    id: "18m",
                    name: Some("18 m"),
                    weglide_id: Some(64),
                    // RES manual, page 1-4
                    wing_area: Some(m2(9.95)),
                    // DMSt, page 2
                    dmst_index: Some(122.),
                    // OLC
                    olc_handicap: Some(122.),
                    // RES manual, page 2-6, with zero or one RES battery. The
                    // limit with two batteries is 575 kg.
                    max_takeoff_mass: Some(kg(600.)),
                    water_tanks: Some(&[RES_WING, TIPS, RES_TAIL, RES_TRIM_TOP, RES_TRIM_BOTTOM]),
                    // RES manual, page 5-2, flap L
                    stall_speed: Some(StallSpeed {
                        speed: kmh(74.),
                        mass: Some(kg(430.)),
                    }),
                    flaps: Some(flaps(9.95, RES_FLAPS)),
                    center_of_gravity_limits: Some(CENTER_OF_GRAVITY_LIMITS_18M),
                    ..res(POLAR_18M)
                },
            ],
        },
    ],
};
