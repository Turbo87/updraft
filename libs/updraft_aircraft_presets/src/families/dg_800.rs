use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
    WaterTank,
};

// Sources:
//
// - "A manual": Flight Manual DG-800A, February 1994, revision 7, October 2004
// - "B manual": Flight Manual DG-800B, March 1998, revision 21, July 2017. The
//   commercial name is DG-808B from serial number 8-219.
// - "C manual": Flight Manual DG-808C, June 2005, revision 4, July 2017
// - "S manual": Flight Manual DG-800S, April 1997, revision 5, May 2015
// - "808S manual": Flight Manual DG-808S, November 2003
// - "C maintenance manual": Maintenance Manual DG-808C, June 2005, with technical
//   note 800/35, April 2009
// - "S maintenance manual": Maintenance Manual DG-800S, April 1997, with
//   technical note 384/8, November 2001
// - "808S maintenance manual": Maintenance Manual DG-808S, November 2003
// - "C leaflet": DG-808C, DG Flugzeugbau, January 2006
// - "808S web page": DG-808S - The Ultimate Competition Glider, DG Flugzeugbau,
//   archived on 2002-10-24
// - "EASA.A.067": Type certificate data sheet EASA.A.067, issue 08, November 2025
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// A page number without the name of a manual is valid for the flight manuals of
// all variants that use the value. Later revisions of the B manual, the C manual,
// and the S manual change no value that the presets use. Later revisions of the A
// manual and the 808S manual were not available.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// All variants can have winglets with both spans. They have no configuration,
// because the DMSt list and WeGlide do not distinguish them. With 18 m, they
// decrease the minimum sink rate by about 0.03 m/s (C manual, page 5.8).
//
// The DG-800B can also have a Mid-West engine. It is not a separate preset. The
// DMSt list, the OLC list, and WeGlide do not distinguish it, and its flight
// manual was not available.

/// The values that all variants and both spans share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2.3
        vra: Some(kmh(190.)),
        va: Some(kmh(190.)),
        max_winch_launch_speed: Some(kmh(150.)),
        max_aerotow_speed: Some(kmh(190.)),
        max_landing_gear_speed: Some(kmh(190.)),
        // A manual, B manual, and C manual, page 2.8, and S manual and 808S manual,
        // page 2.6, as the speed for the load factor with extended airbrakes
        max_airbrake_speed: Some(kmh(270.)),
        ..PresetConfiguration::with_polar(polar)
    }
}

const fn span_15m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "15m",
        name: Some("15 m"),
        // Page 1.5
        wing_area: Some(m2(10.68)),
        // DMSt, page 3
        dmst_index: Some(113.),
        // OLC, which gives this value for the DG-800, DG-800S, DG-808, and DG-808S
        olc_handicap: Some(113.),
        ..base(polar)
    }
}

const fn span_18m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "18m",
        name: Some("18 m"),
        // Page 1.5
        wing_area: Some(m2(11.81)),
        ..base(polar)
    }
}

/// The V<sub>NE</sub> of the DG-800A and the DG-800S. A manual, page 4.24, and S
/// manual, page 4.14.
const VNE_2000M: Vne = Vne {
    speed: kmh(270.),
    constant_up_to: Some(meters(2000.)),
    table: &[
        (meters(3000.), kmh(256.)),
        (meters(4000.), kmh(243.)),
        (meters(5000.), kmh(230.)),
        (meters(6000.), kmh(218.)),
    ],
};

/// The V<sub>NE</sub> of the DG-800B, DG-808C, and DG-808S. Page 2.3 of the B
/// manual, C manual, and 808S manual.
///
/// The cockpit placard in the B manual, page 2.11, still has the lower speeds of
/// [`VNE_2000M`]. The other pages of the B manual (2.3 and 4.25) have the higher
/// speeds.
const VNE_3000M: Vne = Vne {
    speed: kmh(270.),
    constant_up_to: Some(meters(3000.)),
    table: &[],
};

/// Adds the values that the DG-800A, DG-800B, and DG-808C share.
const fn powered(
    configuration: PresetConfiguration,
    settings: &'static [FlapSetting],
) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2.4
        min_approach_speed: Some(kmh(105.)),
        // Page 2.7
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(238.),
            aft: mm(383.),
        })),
        flaps: Some(Flaps::Settings {
            reference_mass: Some(kg(400.)),
            settings,
        }),
        ..configuration
    }
}

/// Adds the values that the DG-800S and the DG-808S share.
const fn glider(
    configuration: PresetConfiguration,
    settings: &'static [FlapSetting],
) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2.4
        min_approach_speed: Some(kmh(96.)),
        // Page 2.5
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(210.),
            aft: mm(350.),
        })),
        flaps: Some(Flaps::Settings {
            reference_mass: Some(kg(340.)),
            settings,
        }),
        ..configuration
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

/// The flap settings of the DG-800A, DG-800B, and DG-808C. Page 2.3 (maximum
/// speeds), and A manual, page 5.10, or B manual and C manual, page 5.11 (switch
/// speeds).
///
/// The manuals give no lower end for setting +8 and no range for setting L.
const fn powered_flaps(switch_speeds: [f64; 5]) -> [FlapSetting; 7] {
    let [minus_14, minus_10, minus_5, neutral, plus_5] = switch_speeds;
    [
        flap("-14", Some(minus_14), 270.),
        flap("-10", Some(minus_10), 270.),
        flap("-5", Some(minus_5), 270.),
        flap("0", Some(neutral), 270.),
        flap("+5", Some(plus_5), 190.),
        flap("+8", None, 190.),
        flap("L", None, 150.),
    ]
}

/// The flap settings of the DG-800S and the DG-808S. Page 2.3 (maximum speeds),
/// and page 5.8 (switch speeds) of the S manual and the 808S manual.
///
/// The manuals give no lower end for setting +13 and no range for setting L.
const fn glider_flaps(switch_speeds: [f64; 5]) -> [FlapSetting; 7] {
    let [minus_9, minus_5, neutral, plus_5, plus_10] = switch_speeds;
    [
        flap("-9", Some(minus_9), 270.),
        flap("-5", Some(minus_5), 270.),
        flap("0", Some(neutral), 270.),
        flap("+5", Some(plus_5), 190.),
        flap("+10", Some(plus_10), 190.),
        flap("+13", None, 190.),
        flap("L", None, 150.),
    ]
}

const fn powered_15m(polar: Polar) -> PresetConfiguration {
    powered(
        span_15m(polar),
        const { &powered_flaps([160., 135., 100., 90., 80.]) },
    )
}
const fn powered_18m(polar: Polar) -> PresetConfiguration {
    powered(
        span_18m(polar),
        const { &powered_flaps([153., 129., 95., 86., 76.]) },
    )
}
const fn glider_15m(polar: Polar) -> PresetConfiguration {
    glider(
        span_15m(polar),
        const { &glider_flaps([148., 125., 92., 83., 74.]) },
    )
}
const fn glider_18m(polar: Polar) -> PresetConfiguration {
    glider(
        span_18m(polar),
        const { &glider_flaps([141., 119., 88., 79., 70.]) },
    )
}

const fn stall_speed(speed: f64, mass: f64) -> Option<StallSpeed> {
    Some(StallSpeed {
        speed: kmh(speed),
        mass: Some(kg(mass)),
    })
}

const DG_800A_15M: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(21),
    // A manual, page 2.7
    max_takeoff_mass: Some(kg(525.)),
    water_tanks: DG_800A_TANKS,
    // A manual, page 5.5
    stall_speed: stall_speed(69., 400.),
    vne: Some(VNE_2000M),
    // A manual, page 5.9
    ..powered_15m(Polar::from_points(
        [
            (kmh(90.), mps(0.59)),
            (kmh(130.), mps(0.91)),
            (kmh(170.), mps(1.61)),
        ],
        kg(38. * 10.68),
    ))
};

const DG_800A_18M: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(77),
    // DMSt, page 2
    dmst_index: Some(119.),
    // OLC
    olc_handicap: Some(118.),
    // A manual, page 2.7
    max_takeoff_mass: Some(kg(525.)),
    water_tanks: DG_800A_TANKS,
    // A manual, page 5.4
    stall_speed: stall_speed(69., 440.),
    vne: Some(VNE_2000M),
    // A manual, page 5.9. The curve ends at about 167 km/h.
    ..powered_18m(Polar::from_points(
        [
            (kmh(90.), mps(0.52)),
            (kmh(130.), mps(0.88)),
            (kmh(165.), mps(1.47)),
        ],
        kg(36. * 11.81),
    ))
};

/// The DG-800B and the DG-808C with 15 m. Both manuals contain the same polar.
const B_AND_C_15M: PresetConfiguration = PresetConfiguration {
    // B manual, page 5.5, and C manual, page 5.4
    stall_speed: stall_speed(73., 440.),
    vne: Some(VNE_3000M),
    // B manual and C manual, page 5.9
    ..powered_15m(Polar::from_points(
        [
            (kmh(90.), mps(0.61)),
            (kmh(130.), mps(0.87)),
            (kmh(170.), mps(1.46)),
        ],
        kg(40. * 10.68),
    ))
};

/// The DG-800B and the DG-808C with 18 m. Both manuals contain the same polar.
const B_AND_C_18M: PresetConfiguration = PresetConfiguration {
    // B manual, page 5.4, and C manual, page 5.5
    stall_speed: stall_speed(66., 400.),
    vne: Some(VNE_3000M),
    // B manual and C manual, page 5.10
    ..powered_18m(Polar::from_points(
        [
            (kmh(90.), mps(0.51)),
            (kmh(130.), mps(0.85)),
            (kmh(170.), mps(1.54)),
        ],
        kg(35. * 11.81),
    ))
};

/// Both versions of the DG-808S with 15 m.
const DG_808S_15M: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(589),
    // 808S manual, page 2.5
    max_takeoff_mass: Some(kg(570.)),
    // 808S manual, page 5.4
    stall_speed: stall_speed(65., 340.),
    vne: Some(VNE_3000M),
    // 808S manual, page 5.6
    ..glider_15m(Polar::from_points(
        [
            (kmh(90.), mps(0.57)),
            (kmh(130.), mps(0.96)),
            (kmh(170.), mps(1.74)),
        ],
        kg(32. * 10.68),
    ))
};

/// Both versions of the DG-808S with 18 m.
const DG_808S_18M: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(593),
    // DMSt, page 2
    dmst_index: Some(120.),
    // OLC
    olc_handicap: Some(119.),
    // 808S manual, page 2.5
    max_takeoff_mass: Some(kg(600.)),
    // 808S manual, page 5.5
    stall_speed: stall_speed(62., 340.),
    vne: Some(VNE_3000M),
    // 808S manual, page 5.7
    ..glider_18m(Polar::from_points(
        [
            (kmh(90.), mps(0.51)),
            (kmh(130.), mps(0.93)),
            (kmh(170.), mps(1.76)),
        ],
        kg(30. * 11.81),
    ))
};

const fn tank(name: &'static str, capacity: f64, dump_time: u64, arm: f64) -> WaterTank {
    WaterTank {
        name,
        capacity: liters(capacity),
        dump_time: Some(seconds(dump_time)),
        arm: Some(mm(arm)),
    }
}

// The flight manuals give the water flow in liters per second and not the dump
// time. The dump time of a wing tank is its capacity divided by this flow. For
// the other tanks, the maintenance manuals give only the longest permitted dump
// time, and the presets use this time.
//
// The tail tank has its own handle. The pilot must open it before the wing
// tanks.

/// A manual, page 2.7 (capacity), page 4.23 (0.5 L/s), and page 6.10 (arm).
const DG_800A_TANKS: Option<&[WaterTank]> = Some(&[tank("Wing", 100., 200, 171.)]);

/// B manual, page 2.7 (capacity), page 4.24 (0.5 L/s), and page 6.10 (arm). The
/// water tanks are an option. The example on page 6.9 uses an arm of 171 mm.
const DG_800B_TANKS: Option<&[WaterTank]> = Some(&[tank("Wing", 100., 200, 178.1)]);

/// C manual, page 2.7 (capacity), page 4.25 (0.7 L/s), and page 6.10 (arm).
const DG_808C_CLASSIC_TANKS: Option<&[WaterTank]> = Some(&[tank("Wing", 100., 143, 174.)]);

/// C manual, page 2.7 (capacities), page 4.25 (0.7 L/s), and page 6.10 (arms),
/// and C maintenance manual, page 1.11 (dump time of the tail tank).
///
/// Wing tanks of 120 L are available on request (C leaflet, page 4). Other pages
/// of the C manual give 174 L for the larger wing tanks (page 7.19), 6.5 L for the
/// tail tank (pages 1.5, 6.8, and 7.19), and an arm of 4550 mm for the tail tank
/// (example on page 6.9).
const DG_808C_COMPETITION_TANKS: Option<&[WaterTank]> =
    Some(&[tank("Wing", 150., 214, 174.), tank("Tail", 6.7, 120, 4400.)]);

/// S manual, page 2.5 (capacities), page 4.13 (0.5 L/s), and page 6.10 (arms),
/// and S maintenance manual, page 14 (dump time of the tail tank).
///
/// Wing tanks of 174 L are an option. The 808S web page says that 120 L is the
/// standard size of this system, which the DG-808S Classic took from the DG-800S.
const DG_800S_TANKS: Option<&[WaterTank]> =
    Some(&[tank("Wing", 120., 240, 171.), tank("Tail", 6.2, 120, 4338.)]);

/// 808S manual, page 2.5 (capacities), page 4.15 (0.7 L/s), and page 6.10
/// (arms), and 808S maintenance manual, page 1.11 (dump time of the tail tank).
///
/// Wing tanks of 174 L are an option (808S web page).
const DG_808S_CLASSIC_TANKS: Option<&[WaterTank]> =
    Some(&[tank("Wing", 120., 171, 191.), tank("Tail", 6.2, 120, 4338.)]);

/// 808S manual, page 2.5 (capacities), page 4.15 (0.7 L/s for each system), and
/// page 6.10 (arms), and 808S maintenance manual, page 1.12 (dump times of the
/// fuselage tanks).
///
/// The tanks form two independent systems. One handle dumps the inner wing tanks
/// and the front fuselage tank, and the other handle dumps the outer wing tanks
/// and the rear fuselage tank. The dump time of a wing tank is the time for its
/// complete system.
///
/// Other pages of the manual give 124 L for the inner wing tanks. They also give
/// 29.5 L and 13.5 L for the fuselage tanks, or 30.5 L and 12.5 L for the first
/// two aircraft.
const DG_808S_COMPETITION_TANKS: Option<&[WaterTank]> = Some(&[
    tank("Wing inner", 120., 214, 200.),
    tank("Fuselage front", 30., 180, 840.),
    tank("Wing outer", 70., 119, 184.),
    tank("Fuselage rear", 13., 100, 1000.),
]);

/// The loading of all variants.
const LOADING: Preset = Preset {
    // Page 6.10. The arm depends on the mass of the pilot and on the center of
    // gravity in flight. This is the arm for 85 kg near the aft limit. It is
    // -556 mm for 55 kg and -533 mm for 110 kg. Near the forward limit, it is
    // -587 mm for 85 kg.
    seats: Some(Seats::One {
        arm: Some(mm(-543.)),
    }),
    // Page 6.10
    baggage_arm: Some(mm(171.)),
    // A manual and B manual, page 7.18, C manual, page 7.23, S manual, page 7.9,
    // and 808S manual, page 7.11 (masses), and page 6.10 (arm).
    //
    // The DG-800S and the DG-808S can also have a box next to the instrument
    // console. It holds three weights of 2.16 kg with an arm of -1215 mm.
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(3. * 2.25),
        piece_mass: Some(kg(2.25)),
        arm: Some(mm(-1743.)),
    }),
    ..Preset::EMPTY
};

/// The battery of the DG-800A, DG-800B, and DG-808C. A manual, page 4.26, B manual,
/// page 4.28, and C manual, page 4.29 (mass for the flight without the engine), and
/// page 6.10 (arm).
const BAGGAGE_BATTERY: &[Equipment] = &[Equipment {
    name: "Baggage battery",
    mass: kg(2.9),
    arm: Some(mm(171.)),
}];

/// The DG-800A and the DG-800LA.
const DG_800A_LOADING: Preset = Preset {
    removable_equipment: BAGGAGE_BATTERY,
    // A manual, page 1.4
    engine: Some(Engine::SelfLaunch(Drive::Petrol)),
    // The fuselage tank. Two wing tanks with 15 L each are an option.
    fuel: Some(Fuel {
        // A manual, page 2.6: total minus unusable fuel
        capacity: Some(liters(22.5 - 0.5)),
        // A manual, page 4.17, which gives 20 to 22 L/h
        consumption_per_hour: Some(liters(22.)),
        // A manual, page 6.10
        arm: Some(mm(335.)),
    }),
    ..LOADING
};

/// The DG-800B and the DG-808C.
const B_AND_C_LOADING: Preset = Preset {
    removable_equipment: BAGGAGE_BATTERY,
    // B manual, page 7.15, and C manual, page 7.19
    engine: Some(Engine::SelfLaunch(Drive::Petrol)),
    // The fuselage tank. Two wing tanks with 10 L each are an option.
    fuel: Some(Fuel {
        // B manual and C manual, page 2.6: usable fuel
        capacity: Some(liters(20.5)),
        // B manual and C manual, page 4.19, which give 20 to 22 L/h
        consumption_per_hour: Some(liters(22.)),
        // B manual and C manual, page 6.10
        arm: Some(mm(335.)),
    }),
    ..LOADING
};

/// The DG-800S and the DG-808S.
const GLIDER_LOADING: Preset = Preset {
    // S manual and 808S manual, page 2.6 (mass) and page 6.10 (arm). The battery
    // is an option. A battery in the baggage compartment can replace it, but the
    // manuals do not give the mass of that battery.
    removable_equipment: &[Equipment {
        name: "Fin battery",
        mass: kg(4.3),
        arm: Some(mm(4272.)),
    }],
    engine: Some(Engine::None),
    ..LOADING
};

pub(crate) const FAMILY: Family = Family {
    name: "DG-800",
    presets: &[
        Preset {
            id: "dg-800a",
            name: "DG-800A",
            alternative_names: &["DG-800"],
            typical_empty_mass: Some(kg(327.)),
            configurations: &[DG_800A_15M, DG_800A_18M],
            ..DG_800A_LOADING
        },
        // The DG-800LA has no separate flight manual. EASA.A.067, pages 21 and 22,
        // gives lower maximum masses. All other limits are the same as for the
        // DG-800A, and technical note 873-1 permits the conversion between the two
        // variants (page 23). The other values therefore come from the DG-800A. The
        // OLC list does not distinguish the DG-800LA.
        Preset {
            id: "dg-800la",
            name: "DG-800LA",
            alternative_names: &["DG-800"],
            typical_empty_mass: Some(kg(327.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(590),
                    // DMSt, page 3
                    dmst_index: Some(112.),
                    // EASA.A.067, page 22
                    max_takeoff_mass: Some(kg(450.)),
                    ..DG_800A_15M
                },
                PresetConfiguration {
                    weglide_id: Some(591),
                    // DMSt, page 2
                    dmst_index: Some(118.),
                    // EASA.A.067, page 22
                    max_takeoff_mass: Some(kg(480.)),
                    ..DG_800A_18M
                },
            ],
            ..DG_800A_LOADING
        },
        Preset {
            id: "dg-808b",
            name: "DG-800B / DG-808B",
            alternative_names: &["DG-800B", "DG-808B", "DG-800", "DG-808"],
            typical_empty_mass: Some(kg(327.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(21),
                    // B manual, page 2.7. The limit for a self-launch is 480 kg.
                    max_takeoff_mass: Some(kg(525.)),
                    water_tanks: DG_800B_TANKS,
                    ..B_AND_C_15M
                },
                PresetConfiguration {
                    weglide_id: Some(77),
                    // DMSt, page 2
                    dmst_index: Some(119.),
                    // OLC
                    olc_handicap: Some(118.),
                    // B manual, page 2.7
                    max_takeoff_mass: Some(kg(525.)),
                    water_tanks: DG_800B_TANKS,
                    ..B_AND_C_18M
                },
            ],
            ..B_AND_C_LOADING
        },
        Preset {
            id: "dg-800s",
            name: "DG-800S",
            alternative_names: &["DG-800"],
            // S manual, page 1.5
            typical_empty_mass: Some(kg(264.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(22),
                    // S manual, page 2.5
                    max_takeoff_mass: Some(kg(525.)),
                    water_tanks: DG_800S_TANKS,
                    // S manual, page 5.5
                    stall_speed: stall_speed(67., 370.),
                    vne: Some(VNE_2000M),
                    // S manual, page 5.7
                    ..glider_15m(Polar::from_points(
                        [
                            (kmh(90.), mps(0.58)),
                            (kmh(130.), mps(0.99)),
                            (kmh(170.), mps(1.7)),
                        ],
                        kg(34. * 10.68),
                    ))
                },
                PresetConfiguration {
                    weglide_id: Some(78),
                    // DMSt, page 2
                    dmst_index: Some(119.),
                    // OLC
                    olc_handicap: Some(119.),
                    // S manual, page 2.5
                    max_takeoff_mass: Some(kg(525.)),
                    water_tanks: DG_800S_TANKS,
                    // S manual, page 5.4
                    stall_speed: stall_speed(66., 400.),
                    vne: Some(VNE_2000M),
                    // S manual, page 5.7. The curve ends at about 168 km/h.
                    ..glider_18m(Polar::from_points(
                        [
                            (kmh(90.), mps(0.5)),
                            (kmh(130.), mps(0.91)),
                            (kmh(165.), mps(1.49)),
                        ],
                        kg(33. * 11.81),
                    ))
                },
            ],
            ..GLIDER_LOADING
        },
        Preset {
            id: "dg-808c-classic",
            name: "DG-808C Classic",
            alternative_names: &["DG-808C", "DG-808"],
            typical_empty_mass: Some(kg(327.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(23),
                    // C manual, page 2.7
                    max_takeoff_mass: Some(kg(525.)),
                    water_tanks: DG_808C_CLASSIC_TANKS,
                    ..B_AND_C_15M
                },
                PresetConfiguration {
                    weglide_id: Some(592),
                    // DMSt, page 2
                    dmst_index: Some(119.),
                    // OLC, which does not distinguish the Classic and the Competition
                    olc_handicap: Some(119.),
                    // C manual, page 2.7
                    max_takeoff_mass: Some(kg(525.)),
                    water_tanks: DG_808C_CLASSIC_TANKS,
                    ..B_AND_C_18M
                },
            ],
            ..B_AND_C_LOADING
        },
        Preset {
            id: "dg-808c-competition",
            name: "DG-808C Competition",
            alternative_names: &["DG-808C", "DG-808"],
            typical_empty_mass: Some(kg(327.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(23),
                    // C manual, page 2.7
                    max_takeoff_mass: Some(kg(540.)),
                    water_tanks: DG_808C_COMPETITION_TANKS,
                    ..B_AND_C_15M
                },
                PresetConfiguration {
                    weglide_id: Some(79),
                    // DMSt, page 2
                    dmst_index: Some(120.),
                    // OLC, which does not distinguish the Classic and the Competition
                    olc_handicap: Some(119.),
                    // C manual, page 2.7
                    max_takeoff_mass: Some(kg(600.)),
                    water_tanks: DG_808C_COMPETITION_TANKS,
                    ..B_AND_C_18M
                },
            ],
            ..B_AND_C_LOADING
        },
        Preset {
            id: "dg-808s-classic",
            name: "DG-808S Classic",
            alternative_names: &["DG-808S", "DG-808"],
            // 808S manual, page 1.5
            typical_empty_mass: Some(kg(268.)),
            configurations: &[
                PresetConfiguration {
                    water_tanks: DG_808S_CLASSIC_TANKS,
                    ..DG_808S_15M
                },
                PresetConfiguration {
                    water_tanks: DG_808S_CLASSIC_TANKS,
                    ..DG_808S_18M
                },
            ],
            ..GLIDER_LOADING
        },
        Preset {
            id: "dg-808s-competition",
            name: "DG-808S Competition",
            alternative_names: &["DG-808S", "DG-808"],
            // 808S manual, page 1.5
            typical_empty_mass: Some(kg(276.)),
            configurations: &[
                PresetConfiguration {
                    water_tanks: DG_808S_COMPETITION_TANKS,
                    ..DG_808S_15M
                },
                PresetConfiguration {
                    water_tanks: DG_808S_COMPETITION_TANKS,
                    ..DG_808S_18M
                },
            ],
            ..GLIDER_LOADING
        },
    ],
};
