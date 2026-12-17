use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
    WaterTank,
};

// Sources:
//
// - "Es manual": Flight Manual AS 33 Es, November 2020, with technical note 3,
//   April 2021
// - "EASA.A.656": Type certificate data sheet EASA.A.656, issue 05, December
//   2022
// - "Announcement": The AS 33 will become an Electric Self-launcher, Alexander
//   Schleicher, retrieved on 2026-12-17
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// A page number without the name of a source is valid for the Es manual.
//
// The diagrams for the polar and the switch speeds of the flaps are preliminary
// estimates.
//
// The flight manual of the AS 33 Me was not available. EASA.A.656 gives the same
// spans, wing areas, maximum masses, and speed limits of the wing for both
// variants. The Me therefore also shares the polar, stall speed, switch speeds,
// airbrake speed, and altitude for the constant V_NE with the Es.

/// The values that both variants and both spans share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // Pages 2.2 and 2.3, and EASA.A.656, pages 6 and 13. The oldest Es have a V_NE
        // of 220 km/h and no permission for winch launches without technical note 1
        // (EASA.A.656, page 9). These are the serial numbers 33001 to 33009 and 33015
        // (technical note 1 of the AS 33 Es, March 2021).
        vra: Some(kmh(200.)),
        va: Some(kmh(200.)),
        max_winch_launch_speed: Some(kmh(140.)),
        max_aerotow_speed: Some(kmh(180.)),
        max_landing_gear_speed: Some(kmh(200.)),
        // Page 4.33
        vne: Some(Vne {
            speed: kmh(270.),
            constant_up_to: Some(meters(3000.)),
            table: &[],
        }),
        // Page 2.11, as the speed for the load factors with extended airbrakes
        max_airbrake_speed: Some(kmh(270.)),
        ..PresetConfiguration::with_polar(polar)
    }
}

const SPAN_15M: PresetConfiguration = PresetConfiguration {
    id: "15m",
    name: Some("15 m"),
    // Page 1.5, and EASA.A.656, pages 5 and 11
    wing_area: Some(m2(8.8)),
    // DMSt, page 3
    dmst_index: Some(116.),
    // OLC
    olc_handicap: Some(116.),
    // Page 2.9, and EASA.A.656, pages 7 and 13
    max_takeoff_mass: Some(kg(550.)),
    // Page 5.4, flap L. The page also gives 82 km/h for 550 kg. This speed is too
    // high for the speeds at 400 and 500 kg and for the speeds with 18 m.
    stall_speed: Some(StallSpeed {
        speed: kmh(65.),
        mass: Some(kg(400.)),
    }),
    // Page 5.13 (switch speeds)
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(400.)),
        settings: &flap_settings([175., 153., 124., 110., 93.]),
    }),
    // Page 5.10
    ..base(Polar::from_points(
        [
            (kmh(90.), mps(0.59)),
            (kmh(130.), mps(0.75)),
            (kmh(170.), mps(1.21)),
        ],
        kg(400.),
    ))
};

const SPAN_18M: PresetConfiguration = PresetConfiguration {
    id: "18m",
    name: Some("18 m"),
    // Page 1.5, and EASA.A.656, pages 5 and 11
    wing_area: Some(m2(10.)),
    // DMSt, page 2
    dmst_index: Some(122.),
    // OLC
    olc_handicap: Some(122.),
    // Page 2.9, and EASA.A.656, pages 7 and 13
    max_takeoff_mass: Some(kg(600.)),
    // Page 5.4, flap L
    stall_speed: Some(StallSpeed {
        speed: kmh(61.),
        mass: Some(kg(400.)),
    }),
    // Page 5.12 (switch speeds)
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(400.)),
        settings: &flap_settings([166., 143., 116., 99., 86.]),
    }),
    // Page 5.9
    ..base(Polar::from_points(
        [
            (kmh(90.), mps(0.48)),
            (kmh(130.), mps(0.71)),
            (kmh(170.), mps(1.23)),
        ],
        kg(400.),
    ))
};

/// The flap settings. Page 2.3, and EASA.A.656, pages 6 and 13 (maximum speeds).
///
/// The switch speeds are the lines in the diagrams for the lowest mass. The
/// diagrams give no lower end for setting 5 and do not show the settings 6 and L.
const fn flap_settings(switch_speeds: [f64; 5]) -> [FlapSetting; 8] {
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

    let [first, second, third, fourth, neutral] = switch_speeds;
    [
        setting("1", Some(first), 270.),
        setting("2", Some(second), 270.),
        setting("3", Some(third), 270.),
        setting("4", Some(fourth), 270.),
        setting("N", Some(neutral), 200.),
        setting("5", None, 200.),
        setting("6", None, 200.),
        setting("L", None, 150.),
    ]
}

/// The inner wing tanks. Page 4.29 (capacity), page 4.32 (dump time), and page
/// 6.11 (arm).
const WING: WaterTank = WaterTank {
    name: "Wing",
    capacity: liters(2. * 67.),
    dump_time: Some(seconds(240)),
    arm: Some(mm(173.)),
};

/// The tanks in the outer wings for 18 m. The outer wings for 15 m have none.
/// Page 4.29 (capacity), page 4.31 (dump time), and page 6.11 (arm of the full
/// tanks).
const TIPS: WaterTank = WaterTank {
    name: "Tips",
    capacity: liters(2. * 18.),
    dump_time: Some(seconds(90)),
    arm: Some(mm(246.)),
};

/// The optional tail tank, which dumps together with the inner wing tanks. Page
/// 4.29 (capacity), page 4.32 (dump time), and page 6.11 (arm).
const TAIL: WaterTank = WaterTank {
    name: "Tail",
    capacity: liters(5.),
    dump_time: Some(seconds(120)),
    arm: Some(mm(4395.)),
};

/// Adds the values of the AS 33 Es that do not depend on the span.
const fn es(
    configuration: PresetConfiguration,
    water_tanks: &'static [WaterTank],
) -> PresetConfiguration {
    PresetConfiguration {
        water_tanks: Some(water_tanks),
        // Page 2.5
        min_approach_speed: Some(kmh(100.)),
        // Page 2.10, and EASA.A.656, page 7
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(220.),
            aft: mm(330.),
        })),
        ..configuration
    }
}

/// Adds the values of the AS 33 Me that do not depend on the span.
///
/// The water tanks of the Es can be different, because the Me has its batteries in
/// the wing (Flight Manual AS 33 Me, supplement C, February 2026, page C.5). The
/// approach speed of the Es is valid for the maximum mass of the Es without water.
/// Both values therefore stay empty.
const fn me(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        // EASA.A.656, page 13
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(240.),
            aft: mm(330.),
        })),
        ..configuration
    }
}

pub(crate) const FAMILY: Family = Family {
    name: "AS 33",
    presets: &[
        // The type certificate has no variant without an engine. It permits the
        // operation of the Es with the engine removed (EASA.A.656, page 9).
        Preset {
            id: "as-33-es",
            name: "AS 33 Es",
            alternative_names: &["AS 33"],
            // Page 6.13, which gives a lower and an upper reference value. This is
            // the upper value for a pilot of 90 kg. It is -565 mm for 70 kg and
            // -530 mm for 115 kg. The lower value is between -615 mm for 70 kg and
            // -550 mm for 115 kg. Page 6.11 of the maintenance manual of the ASG 29 E
            // gives the same arm for 90 kg and the aft limit.
            seats: Some(Seats::One {
                arm: Some(mm(-545.)),
            }),
            // Page 6.8. The compartment behind the headrest. A second compartment
            // with an arm of 200 mm is available only without the engine.
            baggage_arm: Some(mm(150.)),
            propulsion_equipment: &[],
            // Page 6.8, which gives only this maximum mass
            removable_equipment: &[Equipment {
                name: "Oxygen bottle",
                mass: kg(5.),
                arm: Some(mm(210.)),
            }],
            // Page 6.6. The fin also has a compartment for a battery or a trim
            // weight of up to 3.6 kg, with an arm of 4132 mm (page 6.7).
            trim_ballast: Some(TrimBallast {
                name: "Nose",
                max_mass: kg(8.),
                piece_mass: Some(kg(1.)),
                arm: Some(mm(-1700.)),
            }),
            // EASA.A.656, page 5
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // Page 2.6. An optional extension increases the total capacity from 7
                // to 11 L.
                capacity: Some(liters(6.8)),
                // Page 5.17: a full tank is sufficient for at least 35 minutes
                consumption_per_hour: Some(liters(6.8 * 60. / 35.)),
                // Page 6.8
                arm: Some(mm(60.)),
            }),
            typical_empty_mass: Some(kg(300.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(498),
                    ..es(SPAN_15M, &[WING, TAIL])
                },
                PresetConfiguration {
                    weglide_id: Some(495),
                    ..es(SPAN_18M, &[WING, TIPS, TAIL])
                },
            ],
        },
        Preset {
            id: "as-33-me",
            name: "AS 33 Me",
            // Announcement
            typical_empty_mass: Some(kg(415.)),
            // EASA.A.656, page 11
            seats: Some(Seats::One { arm: None }),
            engine: Some(Engine::SelfLaunch(Drive::Electric)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(499),
                    ..me(SPAN_15M)
                },
                PresetConfiguration {
                    weglide_id: Some(496),
                    ..me(SPAN_18M)
                },
            ],
            ..Preset::EMPTY
        },
    ],
};
