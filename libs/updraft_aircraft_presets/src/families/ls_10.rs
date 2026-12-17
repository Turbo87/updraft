use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
    WaterTank,
};

// Sources:
//
// - "Manual": Flight Manual LS10-s and LS10-st, October 2009, German edition,
//   with revision 1 (December 2011) and revision 2 (May 2015). Revision 3 of
//   August 2025 was not available.
// - "Maintenance manual": Maintenance Manual LS10-s and LS10-st, October 2009,
//   English edition, with revision 1, December 2011. Revision 4 of August 2025
//   was not available.
// - "EASA.A.157": Type certificate data sheet EASA.A.157, issue 06, November 2025
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-14, which has no page numbers
//
// A page number without the name of a document is valid for the manual. The two
// variants share all values except the engine, the fuel, and the WeGlide IDs,
// because they differ only by the engine (page 1.2).
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The LS 10-a has no preset. It is a restricted variant with lower limits, and
// only the serial numbers L10-001 and L10-002 belong to it (EASA.A.157, pages 15
// and 16). Its flight manual was not available.

/// The values that both spans share.
const fn base(polar: Polar, flaps: &'static [FlapSetting]) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2.4
        min_approach_speed: Some(kmh(100.)),
        // Page 2.3
        vra: Some(kmh(200.)),
        va: Some(kmh(200.)),
        max_winch_launch_speed: Some(kmh(150.)),
        max_aerotow_speed: Some(kmh(200.)),
        max_landing_gear_speed: Some(kmh(280.)),
        vne: Some(Vne {
            speed: kmh(280.),
            constant_up_to: Some(meters(4500.)),
            table: const {
                &[
                    (meters(5000.), kmh(270.)),
                    (meters(6000.), kmh(256.)),
                    (meters(7000.), kmh(242.)),
                    (meters(8000.), kmh(228.)),
                    (meters(9000.), kmh(215.)),
                    (meters(10000.), kmh(202.)),
                ]
            },
        }),
        // Page 2.9, as the speed for the load factor with extended airbrakes
        max_airbrake_speed: Some(kmh(280.)),
        // Page 2.8
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(230.),
            aft: mm(378.),
        })),
        flaps: Some(Flaps::Settings {
            reference_mass: Some(kg(400.)),
            settings: flaps,
        }),
        water_tanks: Some(WATER_TANKS),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The flap settings -1, 0, +1, +2, and L.
///
/// Page 2.3 gives the maximum speeds of +1, +2, and L. EASA.A.157, pages 5 and
/// 10, gives the ones of -1 and 0. `switch_speeds` contains the speeds of -1, 0,
/// +1, and +2. Page 5.9 gives no lower end for setting L.
const fn flap_settings(switch_speeds: [f64; 4]) -> [FlapSetting; 5] {
    const fn setting(name: &'static str, switch_speed: Option<f64>, max_speed: f64) -> FlapSetting {
        FlapSetting {
            name,
            switch_speed: match switch_speed {
                Some(speed) => Some(kmh(speed)),
                None => None,
            },
            max_speed: Some(kmh(max_speed)),
        }
    }

    let [minus_1, neutral, plus_1, plus_2] = switch_speeds;
    [
        setting("-1", Some(minus_1), 280.),
        setting("0", Some(neutral), 280.),
        setting("+1", Some(plus_1), 200.),
        setting("+2", Some(plus_2), 200.),
        setting("L", None, 150.),
    ]
}

/// The stall speed for flap L and retracted airbrakes.
///
/// The manual gives only calibrated speeds, because the airspeed indicator shows
/// much lower values near the stall (page 5.4).
const fn stall_speed(speed: f64) -> Option<StallSpeed> {
    Some(StallSpeed {
        speed: kmh(speed),
        mass: Some(kg(400.)),
    })
}

const SPAN_15M: PresetConfiguration = PresetConfiguration {
    id: "15m",
    name: Some("15 m"),
    // Page 1.5
    wing_area: Some(m2(10.272)),
    // DMSt, page 3
    dmst_index: Some(113.),
    // OLC
    olc_handicap: Some(113.),
    // Page 2.7
    max_takeoff_mass: Some(kg(540.)),
    // Page 5.4
    stall_speed: stall_speed(69.),
    ..base(
        // Page 5.7
        Polar::from_points(
            [
                (kmh(90.), mps(0.64)),
                (kmh(130.), mps(0.92)),
                (kmh(170.), mps(1.66)),
            ],
            kg(400.),
        ),
        // Page 5.9
        &flap_settings([158., 103., 93., 87.]),
    )
};

const SPAN_18M: PresetConfiguration = PresetConfiguration {
    id: "18m",
    name: Some("18 m"),
    // Page 1.5
    wing_area: Some(m2(11.454)),
    // DMSt, page 2
    dmst_index: Some(119.),
    // OLC
    olc_handicap: Some(118.),
    // Page 2.7
    max_takeoff_mass: Some(kg(600.)),
    // Page 5.5
    stall_speed: stall_speed(66.),
    ..base(
        // Page 5.8
        Polar::from_points(
            [
                (kmh(90.), mps(0.54)),
                (kmh(130.), mps(0.88)),
                (kmh(170.), mps(1.71)),
            ],
            kg(400.),
        ),
        // Page 5.9
        &flap_settings([149., 98., 90., 83.]),
    )
};

/// Page 6.5 (capacities), page 6.13 (arms), and maintenance manual, page 1.15
/// (longest permitted dump times).
///
/// The tanks form two independent systems (pages 1.4, 4.5, and 4.6). One handle
/// dumps the inner wing tanks and the rear tail tank. The other handle dumps the
/// outer and center wing tanks and the front tail tank. The outer and center wing
/// tanks have the same arm, so they are one tank here. Its dump time is the one of
/// the center tanks, because the limit for the outer tanks is only 80 s.
///
/// The manual also gives a flow of about 0.7 L/s for the wing tanks (page 4.22).
/// With this flow, the inner wing tanks take 151 s. This is longer than the limit
/// of the maintenance manual, also with its tolerance of 10 %.
///
/// The front tail tank holds only 3.6 L up to serial number L10-014 (page 4.5) or
/// L10-015 (page 6.5).
const WATER_TANKS: &[WaterTank] = &[
    tank("Wing inner", 106., 125, 196.),
    tank("Tail rear", 4.6, 115, 4160.),
    tank("Wing outer", 83., 125, 189.),
    tank("Tail front", 3.9, 80, 4000.),
];

const fn tank(name: &'static str, capacity: f64, dump_time: u64, arm: f64) -> WaterTank {
    WaterTank {
        name,
        capacity: liters(capacity),
        dump_time: Some(seconds(dump_time)),
        arm: Some(mm(arm)),
    }
}

/// The loading of both variants. The arm of the baggage is empty, because no
/// source gives it.
const LOADING: Preset = Preset {
    // Page 6.12. The arm depends on the mass of the pilot and on the center of
    // gravity in flight. This is the arm for 85 kg near the aft limit. It is
    // -541 mm for 55 kg and -515 mm for 120 kg. Near the forward limit, it is
    // -631 mm for 85 kg.
    seats: Some(Seats::One {
        arm: Some(mm(-529.)),
    }),
    // Page 6.13. Two front batteries are normal, and the other two are options.
    // The baggage battery is below the floor of the baggage compartment. An
    // emergency locator transmitter can take its place (page 7.36).
    removable_equipment: &[
        Equipment {
            name: "Front battery left",
            ..FRONT_BATTERY
        },
        Equipment {
            name: "Front battery right",
            ..FRONT_BATTERY
        },
        Equipment {
            name: "Baggage battery",
            mass: kg(2.5),
            arm: Some(mm(185.)),
        },
        Equipment {
            name: "Fin battery",
            mass: kg(2.6),
            arm: Some(mm(4308.)),
        },
    ],
    // Page 2.9 (number of weights) and page 6.13. The rear fuselage can also hold
    // one weight of 2.5 kg with an arm of 4383 mm.
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(3. * 2.45),
        piece_mass: Some(kg(2.45)),
        arm: Some(mm(-1690.)),
    }),
    ..Preset::EMPTY
};

const FRONT_BATTERY: Equipment = Equipment {
    name: "Front battery",
    mass: kg(2.5),
    arm: Some(mm(-1050.)),
};

pub(crate) const FAMILY: Family = Family {
    name: "LS 10",
    presets: &[
        Preset {
            id: "ls-10-s",
            name: "LS 10-s",
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(295.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(29),
                    ..SPAN_15M
                },
                PresetConfiguration {
                    weglide_id: Some(85),
                    ..SPAN_18M
                },
            ],
            ..LOADING
        },
        Preset {
            id: "ls-10-st",
            name: "LS 10-st",
            // Manual, page 1.5
            typical_empty_mass: Some(kg(333.)),
            // Pages 1.4 and 2.6
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // Page 2.6: usable fuel
                capacity: Some(liters(11.7)),
                // Page 5.11
                consumption_per_hour: Some(liters(10.)),
                // Page 6.13, for the main tank with about 10 L. The manual gives no
                // arm for the feeder tank with about 2 L below it (page 7.29).
                arm: Some(mm(380.)),
            }),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(30),
                    ..SPAN_15M
                },
                PresetConfiguration {
                    weglide_id: Some(86),
                    ..SPAN_18M
                },
            ],
            ..LOADING
        },
    ],
};
