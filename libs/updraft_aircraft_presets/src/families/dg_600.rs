use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
    WaterTank,
};

// Sources:
//
// - "DG-600 manual": Flight Manual DG-600, April 1988, revision 2, February 1994
// - "18 manual": Flight Manual DG-600/18, December 1991, revision 3, February 2006
// - "18 M manual": Flight Manual DG-600/18 M, December 1991, revision 3, March 1997
// - "TN DG-SS-07": Technical note DG-SS-07, August 2021, with the changed pages of
//   revision 4 for the flight manuals of all variants
// - "TN 866-2": Technical note 866-2, December 1991, conversion of the DG-600 M to
//   the DG-600/18 M
// - "Type overview": table of all DG types, DG Flugzeugbau, data until December 2005
// - "EASA.A.239": Type certificate data sheet EASA.A.239, issue 11, November 2025
// - "Older type overview": the Type overview with data until December 2004
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// A page number without the name of a manual is valid for the flight manuals of
// all variants that use the value. Revision 3 of the DG-600 manual, February 2006,
// was not available. Page 4.14 is the only page with data that it changes, and the
// same page in revision 3 of the 18 manual has the same V<sub>NE</sub> table.
//
// The DG-600 M has its own flight manual of June 1991, but only its pages from TN
// DG-SS-07 were available. They give the speed limits. EASA.A.239, page 76, confirms
// the maximum masses and the center of gravity limits. The other values come from
// the 18 M manual, except the switch speed of the flap setting -15. TN 866-2 adds
// the 18 m tips and local reinforcements of the wing, and reduces the speed limits
// and the range of the flaps. It changes no other value of the presets.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// All variants can have winglets with all spans. They have no configuration,
// because the DMSt list and WeGlide do not distinguish them. The manuals give no
// polar for them. They improve the best glide ratio by about 1 point with 17 m
// (page 9.3) and by about half a point with 18 m (page 9.4).

/// The limits that differ between the variants, with one column from the tables
/// of the stall speeds and the flap settings.
struct SpeedTable {
    /// The limit in km/h in rough air, for full control movements, in aerotow, for
    /// the landing gear, and for the flap settings +5 and +10.
    speed_limit: f64,
    /// The wing loading of the column in kg/m².
    wing_loading: f64,
    /// The stall speed in km/h with flap setting L.
    stall_speed: f64,
    flaps: &'static [FlapSetting],
}

/// The DG-600 and the DG-600 M. TN DG-SS-07, page 2.3 (limits), and DG-600 manual,
/// page 5.4 (stall speeds) and page 5.7 (switch speeds).
const DG_600_30: SpeedTable = SpeedTable {
    speed_limit: 200.,
    wing_loading: 30.,
    stall_speed: 64.,
    flaps: &[
        flap("-15", Some(176.), 270.),
        flap("-10", Some(124.), 270.),
        flap("-5", Some(86.), 270.),
        flap("0", Some(77.), 270.),
        flap("+5", Some(72.), 200.),
        flap("+10", None, 200.),
        flap("L", None, 150.),
    ],
};
const DG_600_35: SpeedTable = SpeedTable {
    speed_limit: 200.,
    wing_loading: 35.,
    stall_speed: 69.,
    flaps: &[
        flap("-15", Some(190.), 270.),
        flap("-10", Some(134.), 270.),
        flap("-5", Some(92.), 270.),
        flap("0", Some(83.), 270.),
        flap("+5", Some(78.), 200.),
        flap("+10", None, 200.),
        flap("L", None, 150.),
    ],
};

/// The DG-600/18 and the DG-600/18 M. 18 manual and 18 M manual, page 2.3 (limits)
/// and page 5.4 (stall speeds), and 18 manual, page 5.7, and 18 M manual, page 5.10
/// (switch speeds).
///
/// The English page 2.3 of TN DG-SS-07 gives 200 km/h instead of 185 km/h. This is
/// an error: the German page of the same technical note, which is authoritative,
/// pages 2.4 and 4.9 of the 18 manual, and EASA.A.239, pages 71 and 81, give
/// 185 km/h.
const DG_600_18_30: SpeedTable = SpeedTable {
    speed_limit: 185.,
    wing_loading: 30.,
    stall_speed: 64.,
    flaps: &[
        flap("-10", Some(124.), 270.),
        flap("-5", Some(86.), 270.),
        flap("0", Some(77.), 270.),
        flap("+5", Some(72.), 185.),
        flap("+10", None, 185.),
        flap("L", None, 150.),
    ],
};
const DG_600_18_35: SpeedTable = SpeedTable {
    speed_limit: 185.,
    wing_loading: 35.,
    stall_speed: 69.,
    flaps: &[
        flap("-10", Some(134.), 270.),
        flap("-5", Some(92.), 270.),
        flap("0", Some(83.), 270.),
        flap("+5", Some(78.), 185.),
        flap("+10", None, 185.),
        flap("L", None, 150.),
    ],
};

/// The manuals give no lower end for setting +10 and no range for setting L.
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

/// The area of the wing in m², which converts the wing loadings to masses. DG-600
/// manual and 18 manual, page 1.4, and 18 M manual, page 1.5.
const AREA_15M: f64 = 10.95;
const AREA_17M: f64 = 11.59;
const AREA_18M: f64 = 11.81;

/// The values that all variants and all spans share.
const fn base(table: SpeedTable, wing_area: f64, polar: Polar) -> PresetConfiguration {
    let table_mass = kg(table.wing_loading * wing_area);
    PresetConfiguration {
        wing_area: Some(m2(wing_area)),
        stall_speed: Some(StallSpeed {
            speed: kmh(table.stall_speed),
            mass: Some(table_mass),
        }),
        vra: Some(kmh(table.speed_limit)),
        va: Some(kmh(table.speed_limit)),
        max_winch_launch_speed: Some(kmh(150.)),
        max_aerotow_speed: Some(kmh(table.speed_limit)),
        max_landing_gear_speed: Some(kmh(table.speed_limit)),
        // Page 3.3, which permits the airbrakes up to V<sub>NE</sub>. The 18 M manual,
        // page 2.8, also gives a load factor for this case.
        max_airbrake_speed: Some(kmh(270.)),
        // DG-600 manual and 18 manual, page 4.14, and 18 M manual, page 4.23. The table
        // gives slightly lower speeds than a constant true airspeed.
        vne: Some(Vne {
            speed: kmh(270.),
            constant_up_to: Some(meters(2000.)),
            table: const {
                &[
                    (meters(3000.), kmh(256.)),
                    (meters(4000.), kmh(243.)),
                    (meters(5000.), kmh(230.)),
                    (meters(6000.), kmh(218.)),
                ]
            },
        }),
        flaps: Some(Flaps::Settings {
            reference_mass: Some(table_mass),
            settings: table.flaps,
        }),
        // DG-600 manual and 18 manual, page 2.5, and 18 M manual, page 2.7
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(220.),
            aft: mm(380.),
        })),
        ..PresetConfiguration::with_polar(polar)
    }
}

// The manuals give the maximum takeoff masses on page 2.5 (DG-600 manual and 18
// manual) and page 2.7 (18 M manual). The limit for a self-launch is 440 kg with all
// spans.

const fn span_15m(table: SpeedTable, polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "15m",
        name: Some("15 m"),
        max_takeoff_mass: Some(kg(525.)),
        // DMSt, page 3
        dmst_index: Some(110.),
        // OLC
        olc_handicap: Some(110.),
        ..base(table, AREA_15M, polar)
    }
}

const fn span_17m(table: SpeedTable, polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "17m",
        name: Some("17 m"),
        // The limit with winglets (page 9.2). It is 525 kg without winglets.
        max_takeoff_mass: Some(kg(480.)),
        // DMSt, page 2
        dmst_index: Some(113.),
        // OLC
        olc_handicap: Some(114.),
        ..base(table, AREA_17M, polar)
    }
}

const fn span_18m(table: SpeedTable, polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "18m",
        name: Some("18 m"),
        max_takeoff_mass: Some(kg(480.)),
        // DMSt, page 2
        dmst_index: Some(116.),
        // OLC
        olc_handicap: Some(116.),
        ..base(table, AREA_18M, polar)
    }
}

const fn polar(sinks: [(f64, f64); 3], mass: f64) -> Polar {
    let [(v1, w1), (v2, w2), (v3, w3)] = sinks;
    Polar::from_points(
        [(kmh(v1), mps(w1)), (kmh(v2), mps(w2)), (kmh(v3), mps(w3))],
        kg(mass),
    )
}

/// DG-600 manual and 18 manual, page 5.6. The curves are the same in both manuals.
/// The 17 m curve ends at about 151 km/h.
const POLAR_15M: Polar = polar([(90., 0.58), (130., 0.98), (170., 1.7)], 33.3 * AREA_15M);
const POLAR_17M: Polar = polar([(90., 0.53), (130., 0.93), (150., 1.25)], 31.8 * AREA_17M);

/// 18 manual, page 5.6. The curve ends at about 153 km/h.
const POLAR_18M: Polar = polar([(90., 0.51), (130., 0.91), (150., 1.21)], 32. * AREA_18M);

/// 18 M manual, page 5.9. The 17 m curve and the 18 m curve end at about 157 km/h.
const M_POLAR_15M: Polar = polar([(90., 0.6), (130., 0.93), (170., 1.6)], 37. * AREA_15M);
const M_POLAR_17M: Polar = polar([(90., 0.54), (130., 0.9), (150., 1.2)], 35. * AREA_17M);
const M_POLAR_18M: Polar = polar([(90., 0.52), (130., 0.88), (150., 1.17)], 35. * AREA_18M);

/// Adds the values that the DG-600 and the DG-600/18 share.
const fn glider(weglide_id: u32, configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        weglide_id: Some(weglide_id),
        // Page 2.4
        min_approach_speed: Some(kmh(96.)),
        // Wing tanks of 2 × 65 L are the other size (page 7.7). The manuals do not say
        // which size is standard, but the type overview gives only 180 L.
        water_tanks: Some(const { &[wing_tank(2. * 90., 360), fin_tank(6.)] }),
        ..configuration
    }
}

/// Adds the values that the DG-600 M and the DG-600/18 M share.
const fn motorglider(weglide_id: u32, configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        weglide_id: Some(weglide_id),
        // Page 2.4
        min_approach_speed: Some(kmh(100.)),
        // Page 7.15. The fin tank is an option.
        water_tanks: Some(const { &[wing_tank(2. * 60., 240), fin_tank(4.)] }),
        ..configuration
    }
}

/// - Dump time: the capacity divided by the rate of 0.5 L/s from the DG-600 manual
///   and the 18 manual, page 4.13, and the 18 M manual, page 4.22. The manuals do
///   not say if this is the rate of one tank or of both tanks. The preset uses the
///   longer time.
/// - Arm: DG-600 manual, page 6.10, 18 manual, page 6.11, and 18 M manual, page 6.13
const fn wing_tank(capacity: f64, dump_time: u64) -> WaterTank {
    WaterTank {
        name: "Wing",
        capacity: liters(capacity),
        dump_time: Some(seconds(dump_time)),
        arm: Some(mm(218.)),
    }
}

/// The tank that balances the water in the wings. The pilot must dump it before the
/// wing tanks.
///
/// - Capacity: DG-600 manual and 18 manual, page 7.8, and 18 M manual, page 7.15
/// - Dump time: the flight manuals do not give it, and the maintenance manuals were
///   not available.
/// - Arm: DG-600 manual, page 6.10, 18 manual, page 6.11, and 18 M manual, page 6.13
const fn fin_tank(capacity: f64) -> WaterTank {
    WaterTank {
        name: "Tail",
        capacity: liters(capacity),
        dump_time: None,
        arm: Some(mm(4378.)),
    }
}

/// The loading of all variants. DG-600 manual, page 6.10, 18 manual, page 6.11, and
/// 18 M manual, page 6.13.
const LOADING: Preset = Preset {
    // The arm depends on the mass of the pilot and on the center of gravity in
    // flight. This is the arm for 85 kg near the aft limit. It is -516 mm for 55 kg
    // and -493 mm for 110 kg. Near the forward limit, it is -547 mm for 85 kg.
    seats: Some(Seats::One {
        arm: Some(mm(-503.)),
    }),
    baggage_arm: Some(mm(210.)),
    ..Preset::EMPTY
};

/// The DG-600 and the DG-600/18. The arms are on the same pages as in [`LOADING`].
const GLIDER_LOADING: Preset = Preset {
    // DG-600 manual, page 7.9, and 18 manual, page 7.10. The battery is an option. The
    // empty mass in the weighing report includes it (page 6.2). A battery in the
    // baggage compartment can replace it, but the manuals of the gliders do not give
    // the mass of that battery.
    removable_equipment: &[Equipment {
        name: "Fin battery",
        mass: kg(4.3),
        arm: Some(mm(4312.)),
    }],
    // Page 7.9. The box is next to the instrument console. The mass is the minimum
    // mass of a weight.
    trim_ballast: Some(TrimBallast {
        name: "Cockpit",
        max_mass: kg(3. * 2.16),
        piece_mass: Some(kg(2.16)),
        arm: Some(mm(-1175.)),
    }),
    engine: Some(Engine::None),
    ..LOADING
};

/// The DG-600 M and the DG-600/18 M. The arms are on the same page as in
/// [`LOADING`].
const MOTORGLIDER_LOADING: Preset = Preset {
    // Page 4.25. This battery replaces the engine batteries for the flight without
    // the engine. That flight also needs a heavier tail wheel.
    removable_equipment: &[Equipment {
        name: "Baggage battery",
        mass: kg(2.9),
        arm: Some(mm(210.)),
    }],
    // Page 7.18
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(3. * 2.25),
        piece_mass: Some(kg(2.25)),
        arm: Some(mm(-1703.)),
    }),
    // Page 1.4
    engine: Some(Engine::SelfLaunch(Drive::Petrol)),
    fuel: Some(Fuel {
        // Page 2.6: usable fuel
        capacity: Some(liters(22.)),
        // Page 5.12, in level flight: 120 km/h and 12 km/L. The range of 205 km on the
        // same page does not agree with this value, but the range of 145 NM does.
        consumption_per_hour: Some(liters(120. / 12.)),
        arm: Some(mm(375.)),
    }),
    ..LOADING
};

pub(crate) const FAMILY: Family = Family {
    name: "DG-600",
    presets: &[
        Preset {
            id: "dg-600",
            name: "DG-600",
            typical_empty_mass: Some(kg(260.)),
            configurations: &[
                glider(35, span_15m(DG_600_35, POLAR_15M)),
                glider(114, span_17m(DG_600_30, POLAR_17M)),
            ],
            ..GLIDER_LOADING
        },
        Preset {
            id: "dg-600-18",
            name: "DG-600/18",
            alternative_names: &["DG-600"],
            typical_empty_mass: Some(kg(260.)),
            configurations: &[
                glider(35, span_15m(DG_600_18_35, POLAR_15M)),
                glider(114, span_17m(DG_600_18_30, POLAR_17M)),
                glider(100, span_18m(DG_600_18_30, POLAR_18M)),
            ],
            ..GLIDER_LOADING
        },
        Preset {
            id: "dg-600m",
            name: "DG-600 M",
            // Older type overview, page 1, for 17 m
            typical_empty_mass: Some(kg(310.)),
            configurations: &[
                motorglider(36, span_15m(DG_600_35, M_POLAR_15M)),
                motorglider(115, span_17m(DG_600_35, M_POLAR_17M)),
            ],
            ..MOTORGLIDER_LOADING
        },
        Preset {
            id: "dg-600-18m",
            name: "DG-600/18 M",
            alternative_names: &["DG-600 M", "DG-600M/18M"],
            // Older type overview, page 1, for 18 m
            typical_empty_mass: Some(kg(312.)),
            configurations: &[
                motorglider(36, span_15m(DG_600_18_35, M_POLAR_15M)),
                motorglider(115, span_17m(DG_600_18_35, M_POLAR_17M)),
                motorglider(101, span_18m(DG_600_18_35, M_POLAR_18M)),
            ],
            ..MOTORGLIDER_LOADING
        },
    ],
};
