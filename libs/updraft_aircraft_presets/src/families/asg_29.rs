use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
    WaterTank,
};

// Sources:
//
// - "ASG 29 manual": Flight Manual ASW 27-18, April 2007, German edition
// - "E manual": Flight Manual ASW 27-18 E, December 2007, with technical note 13,
//   September 2015. This edition is for the Es. Technical note 13 changes no
//   limit that the presets use, so the values are also valid for the E.
// - "Maintenance manual": Maintenance Manual ASW 27-18 E, December 2007, with
//   technical note 13, September 2015
// - "EASA.A.220": Type certificate data sheet EASA.A.220, issue 07, June 2023
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers. It does
//   not distinguish the E and the Es.
//
// A page number without the name of a manual is valid for both flight manuals.

/// The values that all variants and both spans share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // Page 4.30 (capacities), page 4.32 (dump times), and page 4.33 (arms). The
        // arm of the wing tank is valid for a full tank. The tail tank is an option.
        // The manuals say only that it empties in less than half the time of the wing
        // tanks, so its dump time is this upper limit.
        //
        // The ASG 29 can also have a fuselage tank of 32 L with an arm of 487 mm and
        // its own lever. It is not in the list.
        water_tanks: Some(
            const {
                &[
                    WaterTank {
                        name: "Wing",
                        capacity: liters(2. * 85.),
                        dump_time: Some(seconds(240)),
                        arm: Some(mm(206.)),
                    },
                    WaterTank {
                        name: "Tail",
                        capacity: liters(5.),
                        dump_time: Some(seconds(240 / 2)),
                        arm: Some(mm(4280.)),
                    },
                ]
            },
        ),
        // Page 2.4
        min_approach_speed: Some(kmh(100.)),
        // Pages 2.2 and 2.3
        vra: Some(kmh(210.)),
        va: Some(kmh(210.)),
        max_winch_launch_speed: Some(kmh(140.)),
        max_aerotow_speed: Some(kmh(170.)),
        max_landing_gear_speed: Some(kmh(200.)),
        // Page 4.34
        vne: Some(Vne {
            speed: kmh(270.),
            constant_up_to: Some(meters(3500.)),
            table: &[],
        }),
        // Page 2.10, as the speed for the load factors with extended airbrakes
        max_airbrake_speed: Some(kmh(270.)),
        ..PresetConfiguration::with_polar(polar)
    }
}

const fn span_15m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "15m",
        name: Some("15 m"),
        // Page 1.4
        wing_area: Some(m2(9.22)),
        // DMSt, page 3
        dmst_index: Some(114.),
        // OLC
        olc_handicap: Some(114.),
        // Page 2.8
        max_takeoff_mass: Some(kg(550.)),
        // Page 2.9
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(213.),
            aft: mm(335.),
        })),
        ..base(polar)
    }
}

const fn span_18m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "18m",
        name: Some("18 m"),
        // Page 1.4
        wing_area: Some(m2(10.5)),
        // DMSt, page 2
        dmst_index: Some(121.),
        // OLC
        olc_handicap: Some(120.),
        // Page 2.8
        max_takeoff_mass: Some(kg(600.)),
        // Page 2.9
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(217.),
            aft: mm(330.),
        })),
        ..base(polar)
    }
}

/// The flap settings. Page 2.3 (maximum speeds).
///
/// The switch speeds are the lines in the diagrams on page 5.11 (18 m) and page
/// 5.12 (15 m). Both manuals contain the same diagrams. They give no lower end
/// for setting 5 and do not show the settings 6 and L.
const fn flap_settings(switch_speeds: [f64; 4]) -> [FlapSetting; 7] {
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

    let [first, second, third, fourth] = switch_speeds;
    [
        setting("1", Some(first), 270.),
        setting("2", Some(second), 270.),
        setting("3", Some(third), 270.),
        setting("4", Some(fourth), 200.),
        setting("5", None, 200.),
        setting("6", None, 200.),
        setting("L", None, 160.),
    ]
}

/// The ASG 29. The polar and the flap speeds are valid for the lowest mass in
/// the diagrams.
const ASG_29_CONFIGURATIONS: &[PresetConfiguration] = &[
    PresetConfiguration {
        weglide_id: Some(9),
        // ASG 29 manual, page 5.4, flap L
        stall_speed: Some(StallSpeed {
            speed: kmh(65.),
            mass: Some(kg(345.)),
        }),
        flaps: Some(Flaps::Settings {
            reference_mass: Some(kg(350.)),
            settings: &flap_settings([168., 133., 101., 88.]),
        }),
        // ASG 29 manual, page 5.8
        ..span_15m(Polar::from_points(
            [
                (kmh(90.), mps(0.54)),
                (kmh(130.), mps(0.94)),
                (kmh(170.), mps(1.80)),
            ],
            kg(345.),
        ))
    },
    PresetConfiguration {
        weglide_id: Some(70),
        // ASG 29 manual, page 5.4, flap L
        stall_speed: Some(StallSpeed {
            speed: kmh(60.),
            mass: Some(kg(355.)),
        }),
        flaps: Some(Flaps::Settings {
            reference_mass: Some(kg(360.)),
            settings: &flap_settings([171., 126., 96., 84.]),
        }),
        // ASG 29 manual, page 5.7
        ..span_18m(Polar::from_points(
            [
                (kmh(90.), mps(0.47)),
                (kmh(130.), mps(0.93)),
                (kmh(170.), mps(1.75)),
            ],
            kg(355.),
        ))
    },
];

/// The E and the Es without the span and the IDs.
///
/// The diagrams are the same as for the ASG 29, but the E is too heavy for the
/// lowest mass. The polar is therefore the curve for the next mass, and the flap
/// speeds are valid for the same mass. It is also the maximum mass without water
/// (maintenance manual, page 1.6).
const E_15M: PresetConfiguration = PresetConfiguration {
    // E manual, page 5.4, flap L
    stall_speed: Some(StallSpeed {
        speed: kmh(76.),
        mass: Some(kg(470.)),
    }),
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(440.)),
        settings: &flap_settings([188., 150., 116., 99.]),
    }),
    // E manual, page 5.7
    ..span_15m(Polar::from_points(
        [
            (kmh(90.), mps(0.57)),
            (kmh(130.), mps(0.83)),
            (kmh(170.), mps(1.54)),
        ],
        kg(440.),
    ))
};
const E_18M: PresetConfiguration = PresetConfiguration {
    // E manual, page 5.4, flap L
    stall_speed: Some(StallSpeed {
        speed: kmh(71.),
        mass: Some(kg(500.)),
    }),
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(450.)),
        settings: &flap_settings([180., 143., 110., 94.]),
    }),
    // E manual, page 5.7
    ..span_18m(Polar::from_points(
        [
            (kmh(90.), mps(0.48)),
            (kmh(130.), mps(0.78)),
            (kmh(170.), mps(1.49)),
        ],
        kg(450.),
    ))
};

/// The loading of all variants.
///
/// The arms come from the maintenance manual, page 6.13. The maintenance manual
/// of the ASG 29 was not available. Both variants have the same datum, the same
/// length of the fuselage (EASA.A.220, pages 8, 9, 12, and 14), and the same
/// position of the tail tank.
const LOADING: Preset = Preset {
    // Maintenance manual, page 6.11. The arm depends on the mass of the pilot and
    // on the limit. This is the arm of a pilot of 90 kg for the aft limit. It is
    // -565 mm for 70 kg and -530 mm for 105 kg. For the forward limit, the arm is
    // between -615 mm for 70 kg and -550 mm for 115 kg.
    seats: Some(Seats::One {
        arm: Some(mm(-545.)),
    }),
    // The compartment beside the landing gear box
    baggage_arm: Some(mm(200.)),
    // The bottle of 3 L. Page 7.17 of the E manual also permits two US sizes, but
    // gives no mass for them.
    removable_equipment: &[Equipment {
        name: "Oxygen bottle",
        mass: kg(4.4),
        arm: Some(mm(210.)),
    }],
    // Flight manuals, page 7.16 (number of plates). The fin also has a compartment
    // for a battery or a trim weight of up to 6 kg, with an arm of 4132 mm.
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(6. * 1.15),
        piece_mass: Some(kg(1.15)),
        arm: Some(mm(-1700.)),
    }),
    ..Preset::EMPTY
};

/// The E and the Es. They have the same fuel tank.
const E: Preset = Preset {
    // E manual, page 1.3
    engine: Some(Engine::Sustainer(Drive::Petrol)),
    fuel: Some(Fuel {
        // EASA.A.220, page 13, and E manual, page 2.5, without the unusable fuel
        capacity: Some(liters(10.5)),
        // E manual, page 5.16: a full tank is sufficient for at least 50 minutes
        consumption_per_hour: Some(liters(10.5 * 60. / 50.)),
        // Maintenance manual, page 6.13
        arm: Some(mm(150.)),
    }),
    ..LOADING
};

pub(crate) const FAMILY: Family = Family {
    name: "ASG 29",
    presets: &[
        Preset {
            id: "asg-29",
            name: "ASG 29",
            alternative_names: &["ASW 27-18"],
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(280.)),
            configurations: ASG_29_CONFIGURATIONS,
            ..LOADING
        },
        Preset {
            id: "asg-29-e",
            name: "ASG 29 E",
            alternative_names: &["ASW 27-18 E"],
            typical_empty_mass: Some(kg(325.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(10),
                    ..E_15M
                },
                PresetConfiguration {
                    weglide_id: Some(71),
                    ..E_18M
                },
            ],
            ..E
        },
        // The variant with an electric starter. The limits are the same as for the
        // E (EASA.A.220, page 15).
        Preset {
            id: "asg-29-es",
            name: "ASG 29 Es",
            alternative_names: &["ASW 27-18 E"],
            // Maintenance manual, page 1.6
            typical_empty_mass: Some(kg(325.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(11),
                    ..E_15M
                },
                PresetConfiguration {
                    weglide_id: Some(72),
                    ..E_18M
                },
            ],
            ..E
        },
    ],
};
