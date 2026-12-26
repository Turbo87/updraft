use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "ASH 25 manual": Flight Manual ASH 25, November 1987
// - "ASH 25 maintenance manual": Maintenance Manual ASH 25, November 1987
// - "E manual": Flight Manual ASH 25 E, October 1989
// - "E maintenance manual": Maintenance Manual ASH 25 E, October 1989
// - "M manual": Flight Manual ASH 25 M, June 1997
// - "M maintenance manual": Maintenance Manual ASH 25 M, June 1997
// - "Mi manual": Flight Manual ASH 25 Mi, November 2001, amended by technical
//   note 27, January 2008
// - "EASA.A.213": Type certificate data sheet EASA.A.213, issue 06, November
//   2025
// - "EASA.A.076": Type certificate data sheet EASA.A.076, issue 02, August 2007
// - "LBA 858": German type certificate data sheet 858, variant ASH 25 EB,
//   issue 1, December 1997
// - "M web page": technical data of the ASH 25 and the ASH 25 M, Alexander Schleicher,
//   archived on 2001-02-14
// - "ASW 22 BL manual": Flight Manual ASW 22 BL, December 1992, amended by technical
//   note 14, March 2003
// - "ASW 22 B web page": product page of the ASW 22 B, Alexander Schleicher,
//   retrieved on 2026-12-14
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-12, which has no page numbers
//
// The complete manuals of the ASH 25 and the ASH 25 E and the complete
// maintenance manuals were not available. Their pages come from the technical
// notes (TN) of the manufacturer, which contain the amended pages. The comments
// name the technical note of each page.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The ASH 25, E, M, and Mi can have winglets with a span of 25.6 m or 26 m. The
// winglets with 25.6 m are a configuration, although the DMSt list, the OLC list,
// and WeGlide do not distinguish them, because they change the wing area and the
// polar. The data plate also has a separate empty mass for each span (Mi
// manual, page 2.12).

/// The measured polar without winglets for 677 kg, with the best flap setting for each speed.
///
/// M manual, page 5.10 (TN 16), and Mi manual, page 5.11, contain the same
/// diagram of an ASH 25 with 25 m. The other variants with this span have the
/// same wing.
///
/// The first point is at 95 km/h, close to the best glide ratio of the diagram,
/// which is about 54. With a point at 90 km/h, the calculated ratio is only 53.
const POLAR: Polar = Polar::from_points(
    [
        (kmh(95.), mps(0.49)),
        (kmh(130.), mps(0.82)),
        (kmh(170.), mps(1.48)),
    ],
    kg(677.),
);

/// The estimated polar with winglets for 677 kg.
///
/// No available source gives a polar with winglets. **The polar is only an
/// approximation.** This is an exception to the rule that a preset does not
/// estimate a polar, because [`POLAR`] is clearly too low with winglets. The M web
/// page gives a best glide ratio of 57 without winglets and about 60 with them.
///
/// The estimate reduces the sink rates of [`POLAR`] by the effect of the tips with
/// winglets of the ASW 22 BL. Without them, the BL has the wing of the ASW 22 B,
/// which is the wing of the ASH 25 (ASW 22 B web page). The tips decrease the sink
/// rate by about 4 cm/s at low speeds. The effect becomes smaller with speed and
/// disappears at about 180 km/h (ASW 22 BL manual, page 5.6). The estimate assumes
/// a linear change between 90 and 180 km/h. Its best glide ratio is 60.
const POLAR_WINGLETS: Polar = Polar::from_points(
    [
        (kmh(95.), mps(0.45)),
        (kmh(130.), mps(0.8)),
        (kmh(170.), mps(1.48)),
    ],
    kg(677.),
);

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

/// Adds the mass for the switch speeds.
///
/// Mi manual, page 5.13, and E manual, page 5.9 (TN 21), contain the same
/// diagram with the switch speeds for 550 to 790 kg. The page of the M manual
/// was not available. The other variants with this wing use the diagram too. It
/// has one common range for the settings 4 and 5, so they have no switch speed.
const fn flaps(settings: &'static [FlapSetting]) -> Flaps {
    Flaps::Settings {
        reference_mass: Some(kg(680.)),
        settings,
    }
}

/// The maximum speeds of the ASH 25 and the E: page 2.4 of both manuals (TN 11
/// and TN 10). EASA.A.213, pages 7 and 8, gives 220 km/h for the settings 2 and
/// 3 of the ASH 25.
///
/// The maximum speeds of the EB: EASA.A.076, page A-3, and LBA 858, page 3,
/// which adds the setting L.
const FLAPS: &[FlapSetting] = &[
    flap("1", Some(170.), 280.),
    flap("2", Some(130.), 230.),
    flap("3", Some(87.), 230.),
    flap("4", None, 160.),
    flap("5", None, 160.),
    flap("L", None, 140.),
];

/// The maximum speeds of the M and the Mi: page 2.3 of both manuals.
const M_FLAPS: &[FlapSetting] = &[
    flap("1", Some(170.), 285.),
    flap("2", Some(130.), 285.),
    flap("3", Some(87.), 285.),
    flap("4", None, 160.),
    flap("5", None, 160.),
    flap("L", None, 140.),
];

const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

const fn stall_speed(speed: f64, mass: f64) -> Option<StallSpeed> {
    Some(StallSpeed {
        speed: kmh(speed),
        mass: Some(kg(mass)),
    })
}

/// The water bags in the outer wings.
///
/// - Capacity: ASH 25 manual, page 6.6 (TN 6), E manual, page 6.6 (TN 21), and
///   M manual and Mi manual, page 6.7. The bags are an option for the M and the
///   Mi.
/// - Dump time: E manual, page 4.32 (TN 21), and Mi manual, page 4.32. The
///   ASH 25 and the M have the same water bags.
/// - Arm: ASH 25 maintenance manual, page 6.15 (TN 6), and M maintenance manual,
///   page 6.18 (TN 23). The E and the Mi have the same wing.
///
/// Other bags in the inner wings increase the capacity to 180 L. They are an
/// option for the ASH 25 (ASH 25 manual, pages 6.5 and 6.6, TN 6). The E can have
/// them only without its engine (E maintenance manual, page 2.47, TN 21).
const WATER_TANKS: &[WaterTank] = &[WaterTank {
    name: "Wing",
    capacity: liters(120.),
    dump_time: Some(seconds(200)),
    arm: Some(mm(207.)),
}];

/// The values that the ASH 25 and the E share with both spans.
const ASH_25: PresetConfiguration = PresetConfiguration {
    water_tanks: Some(WATER_TANKS),
    // ASH 25 manual, page 2.6 (TN 6), and E manual, page 2.6 (TN 10)
    min_approach_speed: Some(kmh(90.)),
    // ASH 25 manual and E manual, page 2.3 (TN 11 and TN 10). These limits are
    // valid for an aircraft with removable winglets, also when it flies with
    // 25 m. They are 185 km/h for an aircraft without this option (EASA.A.213,
    // pages 7, 8, 14, and 15).
    vra: Some(kmh(180.)),
    va: Some(kmh(180.)),
    // ASH 25 manual, page 2.2 (TN 11), and E manual, page 2.6 (TN 10). The
    // available pages do not say how the speed decreases with altitude.
    vne: Some(Vne {
        speed: kmh(280.),
        constant_up_to: None,
        table: &[],
    }),
    // ASH 25 manual and E manual, page 2.4 (TN 11 and TN 10)
    max_winch_launch_speed: Some(kmh(130.)),
    // EASA.A.213, pages 8 and 15. The limit is 185 km/h without the option of
    // removable winglets. The E manual, page 2.5 (TN 10), gives only 185 km/h.
    max_landing_gear_speed: Some(kmh(180.)),
    flaps: Some(flaps(FLAPS)),
    ..PresetConfiguration::with_polar(POLAR)
};

/// The values that the M and the Mi share with both spans. The page numbers are
/// valid for both manuals.
const ASH_25_M: PresetConfiguration = PresetConfiguration {
    // Page 2.8. The limit is 777 kg without water and without fuel in the wing.
    max_takeoff_mass: Some(kg(790.)),
    water_tanks: Some(WATER_TANKS),
    // Page 5.4, flap L
    stall_speed: stall_speed(69., 650.),
    // Page 2.5
    min_approach_speed: Some(kmh(100.)),
    // Page 2.2
    vra: Some(kmh(185.)),
    // Page 2.3
    va: Some(kmh(185.)),
    max_winch_launch_speed: Some(kmh(130.)),
    max_aerotow_speed: Some(kmh(160.)),
    // Page 2.4
    max_landing_gear_speed: Some(kmh(185.)),
    // Page 4.33. The table of the manual has steps. For example, 246 km/h is the
    // limit for all altitudes between 3000 and 5000 m. The manual also says that
    // the limits above 3000 m are a constant true airspeed of 317 km/h.
    vne: Some(Vne {
        speed: kmh(285.),
        constant_up_to: Some(meters(3000.)),
        table: &[
            (meters(5000.), kmh(246.)),
            (meters(7000.), kmh(220.)),
            (meters(9000.), kmh(196.)),
            (meters(11000.), kmh(173.)),
            (meters(13000.), kmh(148.)),
        ],
    }),
    // Page 2.9
    max_airbrake_speed: Some(kmh(285.)),
    flaps: Some(flaps(M_FLAPS)),
    // Page 2.8
    center_of_gravity_limits: center_of_gravity_limits(220., 400.),
    ..PresetConfiguration::with_polar(POLAR)
};

/// The limits of the EB.
const ASH_25_EB: PresetConfiguration = PresetConfiguration {
    // EASA.A.076, page A-3
    vra: Some(kmh(185.)),
    va: Some(kmh(185.)),
    vne: Some(Vne {
        speed: kmh(280.),
        constant_up_to: None,
        table: &[],
    }),
    max_winch_launch_speed: Some(kmh(130.)),
    max_aerotow_speed: Some(kmh(160.)),
    max_landing_gear_speed: Some(kmh(185.)),
    flaps: Some(flaps(FLAPS)),
    center_of_gravity_limits: center_of_gravity_limits(250., 400.),
    ..PresetConfiguration::with_polar(POLAR)
};

/// The configuration without winglets.
const fn span_25m(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        name: Some("25 m"),
        // ASH 25 manual, page 1.4 (TN 17), and page 1.5 of the E manual (TN 18),
        // the M manual (TN 18), and the Mi manual
        wing_area: Some(m2(16.31)),
        // DMSt, page 1. The list does not name the Mi with this span, but
        // EASA.A.213, page 19, says that "ASH 25 Mi" is a sales designation of
        // the M.
        dmst_index: Some(122.),
        // OLC
        olc_handicap: Some(122.),
        ..configuration
    }
}

/// The values that both types of winglets change in the same way.
///
/// The limits are the same for both spans with winglets (EASA.A.213, pages 8, 15,
/// 22, and 23).
const fn with_winglets(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        polar: POLAR_WINGLETS,
        // Winglets decrease the stall speed by about 1 km/h (page 5.4 of the
        // four flight manuals).
        stall_speed: match configuration.stall_speed {
            Some(StallSpeed { speed, mass }) => Some(StallSpeed {
                speed: kmh(speed.as_kilometers_per_hour() - 1.),
                mass,
            }),
            None => None,
        },
        ..configuration
    }
}

/// The configuration with the winglets of 0.35 m.
const fn span_25_6m(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "25-6m",
        name: Some("25.6 m"),
        // The same pages as for 25 m
        wing_area: Some(m2(16.46)),
        // DMSt, page 1. The list has a separate entry only for 26 m and more, so
        // this is the index for 25 m.
        dmst_index: Some(122.),
        // OLC, which has no separate entry for this span either
        olc_handicap: Some(122.),
        ..with_winglets(configuration)
    }
}

/// The configuration with the winglets of 0.53 m.
const fn span_26m(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "26m",
        name: Some("26 m"),
        // The same pages as for 25 m
        wing_area: Some(m2(16.62)),
        // DMSt, page 1
        dmst_index: Some(123.),
        // OLC
        olc_handicap: Some(123.),
        ..with_winglets(configuration)
    }
}

const ASH_25_GLIDER: PresetConfiguration = PresetConfiguration {
    // ASH 25 manual, page 2.6 (TN 6)
    max_takeoff_mass: Some(kg(750.)),
    // ASH 25 manual, page 5.4 (TN 11), flap L
    stall_speed: stall_speed(69., 630.),
    // ASH 25 manual, page 2.4 (TN 11). The limit is 185 km/h without the option
    // of removable winglets (EASA.A.213, page 7).
    max_aerotow_speed: Some(kmh(180.)),
    // ASH 25 manual, page 2.7 (TN 11)
    center_of_gravity_limits: center_of_gravity_limits(190., 390.),
    ..ASH_25
};

/// The E without TN 21.
///
/// TN 21 is an optional modification for all serial numbers. It increases the
/// maximum takeoff mass to 790 kg, V<sub>NE</sub> to 285 km/h, V<sub>RA</sub>,
/// V<sub>A</sub>, and the maximum landing gear speed to 185 km/h, the maximum
/// speed of flap setting 1 to 285 km/h, and the approach speed to 100 km/h
/// (E manual, pages 2.2 to 2.8, TN 21).
const ASH_25_E: PresetConfiguration = PresetConfiguration {
    // E manual, page 2.8 (TN 5). The limit is 735 kg without water and with fuel
    // in the wing.
    max_takeoff_mass: Some(kg(750.)),
    // E manual, page 5.4 (TN 10), flap L
    stall_speed: stall_speed(74., 750.),
    // E manual, page 2.4 (TN 10)
    max_aerotow_speed: Some(kmh(160.)),
    // E manual, page 2.9 (TN 10)
    center_of_gravity_limits: center_of_gravity_limits(210., 400.),
    ..ASH_25
};

/// The arms of the seats and the baggage.
///
/// ASH 25 maintenance manual, pages 6.13, 6.15, and 6.16 (TN 6). The arm of a
/// pilot becomes smaller with a higher mass. These are the arms for 82 kg in the front
/// seat and 90 kg in the rear seat, including the parachute. Between 70 and
/// 110 kg, they change by less than 10 mm in the front seat and less than 20 mm
/// in the rear seat.
///
/// No available page gives the arms of the seats for the E, M, and Mi. They have
/// a fuselage of the same length. M maintenance manual, page 6.18 (TN 23), gives
/// the same arms of the baggage and of both instrument panels.
///
/// Optional trim weights in front of the front seat are not in the preset,
/// because the available pages do not give their maximum mass.
const LOADING: Preset = Preset {
    seats: Some(Seats::Tandem {
        front_arm: Some(mm(-1328.)),
        rear_arm: Some(mm(-347.)),
    }),
    baggage_arm: Some(mm(180.)),
    ..Preset::EMPTY
};

/// ASH 25 maintenance manual, page 6.15 (TN 6), E maintenance manual, page 6.9
/// (TN 21), and M maintenance manual, page 6.18 (TN 23).
const FIN_BATTERY: Equipment = Equipment {
    name: "Fin battery",
    mass: kg(4.),
    arm: Some(mm(5400.)),
};

// The equipment of the M and the Mi. The maintenance manual of the Mi was not
// available, so it has the values of the M, which has the same fuselage.
//
// M maintenance manual, page 6.18 (TN 23). Both aircraft have space for two
// oxygen bottles of 3 L in the baggage compartment (M manual, page 7.26, and Mi
// manual, page 7.30).
const M_OXYGEN_BOTTLE_1: Equipment = Equipment {
    name: "Oxygen bottle 1",
    mass: kg(4.22),
    arm: Some(mm(414.)),
};
const M_OXYGEN_BOTTLE_2: Equipment = Equipment {
    name: "Oxygen bottle 2",
    ..M_OXYGEN_BOTTLE_1
};
const M_BAROGRAPH: Equipment = Equipment {
    name: "Barograph",
    mass: kg(1.5),
    arm: Some(mm(2140.)),
};

const fn m_fuel(consumption_per_hour: f64) -> Option<Fuel> {
    Some(Fuel {
        // M manual and Mi manual, page 2.10: 8.5 L in the fuselage and 2 × 15 L
        // in the wing, minus 0.4 L of unusable fuel. The wing tanks are removable.
        capacity: Some(liters(38.1)),
        consumption_per_hour: Some(liters(consumption_per_hour)),
        // M maintenance manual, page 6.18 (TN 23). The wing tanks have the arm of
        // the water (page 6.17, TN 23).
        arm: Some(mm((8.5 * 250. + 30. * 207.) / (8.5 + 30.))),
    })
}

pub(crate) const FAMILY: Family = Family {
    name: "ASH 25",
    presets: &[
        // This preset also covers the ASH 25 with the preparation for an engine
        // (TN 1), which has the same limits (EASA.A.213, pages 5 to 10). Its
        // oxygen bottle has another position: 5.4 kg with an arm of 2026 mm
        // (ASH 25 maintenance manual, page 6.12, TN 1).
        Preset {
            id: "ash-25",
            name: "ASH 25",
            // ASH 25 maintenance manual, page 6.15 (TN 6)
            removable_equipment: &[
                FIN_BATTERY,
                Equipment {
                    name: "Two oxygen bottles",
                    mass: kg(9.7),
                    arm: Some(mm(700.)),
                },
            ],
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(470.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(395),
                    ..span_25m(ASH_25_GLIDER)
                },
                PresetConfiguration {
                    weglide_id: Some(395),
                    ..span_25_6m(ASH_25_GLIDER)
                },
                PresetConfiguration {
                    weglide_id: Some(382),
                    ..span_26m(ASH_25_GLIDER)
                },
            ],
            ..LOADING
        },
        Preset {
            id: "ash-25-e",
            name: "ASH 25 E",
            removable_equipment: &[FIN_BATTERY],
            // EASA.A.213, page 12
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // E manual, page 2.10 (TN 10) and page 2.11 (TN 5): 8.5 L in the
                // fuselage and 2 × 15 L in the wing, minus 0.4 L of unusable fuel.
                // An optional fuselage tank has only 5.5 L.
                capacity: Some(liters(38.1)),
                consumption_per_hour: None,
                arm: None,
            }),
            typical_empty_mass: Some(kg(478.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(396),
                    ..span_25m(ASH_25_E)
                },
                PresetConfiguration {
                    weglide_id: Some(396),
                    ..span_25_6m(ASH_25_E)
                },
                PresetConfiguration {
                    weglide_id: Some(383),
                    ..span_26m(ASH_25_E)
                },
            ],
            ..LOADING
        },
        Preset {
            id: "ash-25-m",
            name: "ASH 25 M",
            // M web page, for 25.6 m. The page gives no value for 26 m.
            typical_empty_mass: Some(kg(572.)),
            removable_equipment: &[
                FIN_BATTERY,
                M_OXYGEN_BOTTLE_1,
                M_OXYGEN_BOTTLE_2,
                // M maintenance manual, page 6.18 (TN 23): a bottle of 2 L behind the
                // engine. The Mi manual does not mention this position.
                Equipment {
                    name: "Rear oxygen bottle",
                    mass: kg(3.6),
                    arm: Some(mm(2304.)),
                },
                M_BAROGRAPH,
            ],
            // EASA.A.213, page 20
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            // M manual, page 5.8 (TN 16), for a climb of 30 minutes with takeoff
            // power in the first 5 minutes. The consumption is 9.7 L/h in cruise
            // (page 5.9, TN 16).
            fuel: m_fuel(15.5),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(397),
                    ..span_25m(ASH_25_M)
                },
                PresetConfiguration {
                    weglide_id: Some(397),
                    ..span_25_6m(ASH_25_M)
                },
                PresetConfiguration {
                    weglide_id: Some(385),
                    ..span_26m(ASH_25_M)
                },
            ],
            ..LOADING
        },
        Preset {
            id: "ash-25-mi",
            name: "ASH 25 Mi",
            removable_equipment: &[
                FIN_BATTERY,
                M_OXYGEN_BOTTLE_1,
                M_OXYGEN_BOTTLE_2,
                M_BAROGRAPH,
            ],
            // EASA.A.213, page 20
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            // Mi manual, page 5.8, for a climb of 25 minutes with takeoff power in
            // the first 3 minutes. The consumption is 13 L/h in cruise (page 5.9).
            fuel: m_fuel(18.7),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(397),
                    ..span_25m(ASH_25_M)
                },
                PresetConfiguration {
                    weglide_id: Some(397),
                    ..span_25_6m(ASH_25_M)
                },
                PresetConfiguration {
                    weglide_id: Some(386),
                    ..span_26m(ASH_25_M)
                },
            ],
            ..LOADING
        },
        // The flight manual of the EB was not available. Its limits come from the
        // type certificate.
        //
        // The EB with 27 m has no configuration and the EB 28 has no preset, because
        // no available source gives a polar for these spans.
        Preset {
            id: "ash-25-eb",
            name: "ASH 25 EB",
            // EASA.A.076, pages A-2 and A-4
            seats: Some(Seats::Tandem {
                front_arm: None,
                rear_arm: None,
            }),
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // EASA.A.076, page A-2: total minus unusable fuel
                capacity: Some(liters(40. - 2.)),
                consumption_per_hour: None,
                arm: None,
            }),
            configurations: &[PresetConfiguration {
                // The polar, the wing area, the switch speeds of the flaps, the
                // stall speed, and the approach speed come from the E. The EB uses
                // the drawings of the E (EASA.A.076, page A-2) and has the same
                // span and the same maximum mass.
                stall_speed: ASH_25_E.stall_speed,
                min_approach_speed: ASH_25_E.min_approach_speed,
                // The DMSt list and the OLC list do not name the EB.
                dmst_index: None,
                olc_handicap: None,
                // EASA.A.076, page A-3
                max_takeoff_mass: Some(kg(750.)),
                ..span_25m(ASH_25_EB)
            }],
            ..Preset::EMPTY
        },
    ],
};
