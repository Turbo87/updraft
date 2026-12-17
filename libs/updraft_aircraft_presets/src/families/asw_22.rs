use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "ASW 22 manual": Flight Manual ASW 22, February 1983
// - "ASW 22 maintenance manual": Maintenance Manual ASW 22, February 1983
// - "BL manual": Flight Manual ASW 22 BL, December 1992
// - "BLE manual": Flight Manual ASW 22 BLE, December 1992
// - "50R manual": Flight Manual ASW 22 BLE 50R, September 2002
// - "EASA.A.217": Type certificate data sheet EASA.A.217, issue 03, November 2025
// - "ASW 22 web page", "B web page", and "BE web page": product pages of the variants,
//   Alexander Schleicher, retrieved on 2026-12-14
// - "B polar": speed polar of the ASW 22 B on the website of Alexander Schleicher, copy
//   from 2004-01-07 on web.archive.org
// - "Johnson report": R. H. Johnson, A Flight Test Evaluation of the AS-W22, Soaring,
//   April 1983. The page numbers belong to the PDF of the Soaring Society of America.
// - "BGA sheet": BGA glider data sheet ASW 22, September 2002. The British Gliding
//   Association (BGA) made it from the ASW 22 manual.
// - "ASH 25 maintenance manual": Maintenance Manual ASH 25, November 1987
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-14, which has no page numbers
//
// No complete manual was available. The pages come from the technical notes (TN) of the
// manufacturer, which contain the amended pages. The comments name the technical note of
// each page. For the ASW 22 M, only the type certificate was available.
//
// The sources do not give the arms of the pilot and the baggage, the switch speeds of the
// flaps, and the maximum airbrake speed. They also leave out the approach speed of the B, BL,
// and M, the water tanks of the M, the fuel consumption of the Rotax engine, and the arms of
// the fuel.
//
// Removable trim plates in the nose are not in the presets, because no source gives their
// arm and their maximum mass. A plate has 2 kg in the ASW 22 (ASW 22 manual, page 22, TN 5)
// and 1 kg in the BL (maintenance manual of the BL, page 9.4, TN 14).
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The B and the BL share a preset, and so do the BE and the BLE. The variants with an "L"
// have removable tips, and the speeds and masses in this module are the same. The first tips
// with winglets had 26.4 m (TN 9 of the B). The current ones have 26.58 m (TN 14 of the BL
// and TN 8 of the BLE).
//
// The BLE and the BLE 50R can also have tips with 26.99 m (TN 19). They have no
// configuration, because only four aircraft can use them (EASA.A.217, page 31).

const fn flap(name: &'static str, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: Some(kmh(max_speed)),
    }
}

/// The flap limits, which differ between the variants only for setting 1.
const fn flap_settings(setting_1: f64) -> [FlapSetting; 6] {
    [
        flap("1", setting_1),
        flap("2", 220.),
        flap("3", 220.),
        flap("4", 160.),
        flap("5", 160.),
        flap("L", 130.),
    ]
}

const fn flaps(settings: &'static [FlapSetting]) -> Option<Flaps> {
    Some(Flaps::Settings {
        reference_mass: None,
        settings,
    })
}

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

/// The wing of the ASW 22 and the M without the tip extensions.
const WING_22M: PresetConfiguration = PresetConfiguration {
    id: "22m",
    name: Some("22 m"),
    // WeGlide has no separate ID for the M with this span.
    weglide_id: Some(418),
    // OLC
    olc_handicap: Some(119.),
    // EASA.A.217, page 6. Page 33 gives 14.91 m² for the M.
    wing_area: Some(m2(14.905)),
    // ASW 22 web page, for a wing loading of 32 kg/m². The diagram does not name the span,
    // but the aircraft reaches the other wing loading of 50 kg/m² only with 22 m. No source
    // gives the stall speed with this span.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.49)),
            (kmh(130.), mps(0.85)),
            (kmh(170.), mps(1.63)),
        ],
        kg(32. * 14.905),
    ))
};

/// The wing of the ASW 22 and the M with the tip extensions.
const WING_24M: PresetConfiguration = PresetConfiguration {
    id: "24m",
    name: Some("24 m"),
    // DMSt, page 1, which lists the M as "ASW 22E 24m"
    dmst_index: Some(121.),
    // OLC
    olc_handicap: Some(121.),
    // EASA.A.217, pages 6 and 33
    wing_area: Some(m2(15.49)),
    // Johnson report, page 2, for the flap setting +9.2°, which is setting 5. No source
    // gives the stall speed with the landing setting.
    stall_speed: Some(StallSpeed {
        speed: kt(35.),
        mass: Some(lb(1097.)),
    }),
    // Johnson report, page 4, figure 10, for 1097 lb. No source of the manufacturer gives
    // a polar for this span. The ASW 22 web page gives a best glide ratio of 57 and a
    // minimum sink rate of 0.41 m/s.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.45)),
            (kmh(130.), mps(0.89)),
            (kmh(170.), mps(1.68)),
        ],
        lb(1097.),
    ))
};

/// Adds the values that the ASW 22 has with both spans.
const fn asw_22(wing: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        // ASW 22 manual, page 15 (TN 3). The outer tanks have 120 L (page 19, TN 3). With
        // 24 m, the maximum takeoff mass permits only 185 L. The Johnson report, page 5, gives
        // only 220 L. One of its tanks with 51 L needed 360 s to empty.
        water_tanks: Some(
            const {
                &[WaterTank {
                    name: "Wing",
                    capacity: liters(240.),
                    dump_time: None,
                    arm: None,
                }]
            },
        ),
        // ASW 22 manual, page 21 (TN 5)
        min_approach_speed: Some(kmh(90.)),
        // ASW 22 manual, pages 20 and 21 (TN 5)
        vra: Some(kmh(180.)),
        va: Some(kmh(180.)),
        max_winch_launch_speed: Some(kmh(140.)),
        max_aerotow_speed: Some(kmh(180.)),
        max_landing_gear_speed: Some(kmh(180.)),
        // ASW 22 manual, page 20 (TN 5), and BGA sheet for the altitudes above 3000 m. The
        // table has steps. For example, 250 km/h is the limit for all altitudes between
        // 3000 and 5000 m.
        vne: Some(Vne {
            speed: kmh(280.),
            constant_up_to: Some(meters(3000.)),
            table: const {
                &[
                    (meters(5000.), kmh(250.)),
                    (meters(7000.), kmh(225.)),
                    (meters(9000.), kmh(200.)),
                    (meters(11000.), kmh(175.)),
                    (meters(13000.), kmh(150.)),
                ]
            },
        }),
        // ASW 22 manual, page 21 (TN 5), and EASA.A.217, pages 6 and 7
        flaps: flaps(const { &flap_settings(280.) }),
        // EASA.A.217, page 7
        center_of_gravity_limits: center_of_gravity_limits(270., 400.),
        ..wing
    }
}

/// Adds the limits that the M has with both spans.
const fn asw_22_m(wing: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        // EASA.A.217, page 34
        vra: Some(kmh(175.)),
        va: Some(kmh(175.)),
        // EASA.A.217, page 35
        max_winch_launch_speed: Some(kmh(130.)),
        max_aerotow_speed: Some(kmh(170.)),
        max_landing_gear_speed: Some(kmh(170.)),
        center_of_gravity_limits: center_of_gravity_limits(275., 400.),
        ..wing
    }
}

/// The certificate does not say how the speed decreases with altitude.
const fn m_vne(speed: f64) -> Option<Vne> {
    Some(Vne {
        speed: kmh(speed),
        constant_up_to: None,
        table: &[],
    })
}

/// The arm of the water in the wing with 25 m.
///
/// ASH 25 maintenance manual, page 6.15 (TN 6), which has one arm for all water. The ASW 22 B
/// has the wing of the ASH 25 (B web page).
const WATER_ARM: f64 = 207.;

/// The polar without an engine.
///
/// B polar, for 540 kg. The polar of the B is also valid for the BL with 25 m. The manual
/// says that it was measured in comparison flights in August 1987 (BL manual, page 5.6,
/// TN 14).
const B_POLAR: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.42)),
        (kmh(130.), mps(0.85)),
        (kmh(170.), mps(1.69)),
    ],
    kg(540.),
);

/// The polar with an engine.
///
/// B polar, for 650 kg. It is also valid for the BLE with 25 m and a retracted engine (BLE
/// manual, page 5.8, TN 8).
const BE_POLAR: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.44)),
        (kmh(130.), mps(0.72)),
        (kmh(170.), mps(1.45)),
    ],
    kg(650.),
);

/// The B, and the BL with the tips of the B.
const ASW_22_B: PresetConfiguration = PresetConfiguration {
    // BL manual, page 2.6 (TN 14), and EASA.A.217, page 11
    max_takeoff_mass: Some(kg(750.)),
    // B web page, for the tanks in the inner and the outer wings. No manual page with the
    // capacity or the dump time was available. The maximum takeoff mass permits this amount
    // only with a light pilot.
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(220.),
        dump_time: None,
        arm: Some(mm(WATER_ARM)),
    }]),
    // BL manual, page 5.4 (TN 14), flap L
    stall_speed: stall_speed(65., 540.),
    // EASA.A.217, pages 10 and 11 for the B, and page 15 for the BL. The certificate does
    // not say how VNE decreases with altitude.
    vra: Some(kmh(185.)),
    va: Some(kmh(185.)),
    vne: Some(Vne {
        speed: kmh(280.),
        constant_up_to: None,
        table: &[],
    }),
    max_winch_launch_speed: Some(kmh(140.)),
    max_aerotow_speed: Some(kmh(185.)),
    max_landing_gear_speed: Some(kmh(185.)),
    flaps: flaps(const { &flap_settings(280.) }),
    // BL manual, page 2.6 (TN 14)
    center_of_gravity_limits: center_of_gravity_limits(275., 385.),
    ..PresetConfiguration::with_polar(B_POLAR)
};

/// The BE, and the BLE with the tips of the BE.
const ASW_22_BE: PresetConfiguration = PresetConfiguration {
    // BLE manual, page 2.8 (TN 8), and EASA.A.217, page 20. With 26.6 m, the limit is 850 kg
    // after the optional technical note 10 (BLE manual, page 9.A.2).
    max_takeoff_mass: Some(kg(810.)),
    water_tanks: Some(&[WaterTank {
        // The bags in the outer wings after the optional technical note 10: 50R manual, page
        // 9.B.5. They were shorter before, but no source gives that capacity. Bags in the
        // inner wings are an option. That page does not permit their use with 26.6 m. The wing
        // tanks for fuel replace them, except for a combined bag with about 30 L (50R manual,
        // page 7.21, TN 9).
        name: "Wing",
        capacity: liters(120.),
        // BLE manual, page 9.A.5, and 50R manual, page 9.B.5 (TN 10), which give 0.5 L/s for
        // the outer tanks. The preset uses this rate for both tanks together, because the same
        // amount needs 200 s in the ASH 25.
        dump_time: Some(seconds(240)),
        arm: Some(mm(WATER_ARM)),
    }]),
    // BLE manual, page 5.4 (TN 8), flap L
    stall_speed: stall_speed(70., 630.),
    // 50R manual, page 2.5 (TN 9), for the maximum mass without water. It is 700 kg for the
    // BLE (page 2.8, TN 8) and 725 kg for the 50R (maintenance manual, page 1.8, TN 9).
    min_approach_speed: Some(kmh(100.)),
    // EASA.A.217, pages 19 and 20 for the BE, and pages 24 and 25 for the BLE
    vra: Some(kmh(185.)),
    va: Some(kmh(185.)),
    // The same pages. The altitude comes from the 50R manual, page 2.5 (TN 9), for the same
    // wing and the same speed. Its table for higher altitudes was not available.
    vne: Some(Vne {
        speed: kmh(275.),
        constant_up_to: Some(meters(3000.)),
        table: &[],
    }),
    max_winch_launch_speed: Some(kmh(140.)),
    max_aerotow_speed: Some(kmh(185.)),
    max_landing_gear_speed: Some(kmh(185.)),
    flaps: flaps(const { &flap_settings(275.) }),
    // BLE manual, page 2.8 (TN 8)
    center_of_gravity_limits: center_of_gravity_limits(275., 384.),
    ..PresetConfiguration::with_polar(BE_POLAR)
};

/// The BLE 50R.
///
/// EASA.A.217, pages 29 and 30, gives the same limits as for the BLE, except for the
/// aerotow. The maximum takeoff mass is also 850 kg after technical note 10 (50R manual,
/// page 9.B.2).
const ASW_22_BLE_50R: PresetConfiguration = PresetConfiguration {
    // EASA.A.217, page 30
    max_aerotow_speed: Some(kmh(160.)),
    // 50R manual, page 5.5 (TN 9), flap L. The diagram has higher speeds than the table of the BLE
    // manual.
    stall_speed: stall_speed(73., 650.),
    ..ASW_22_BE
};

/// The configuration with the tips of the B and the BE.
const fn span_25m(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "25m",
        name: Some("25 m"),
        // BL manual, page 1.4 (TN 14), BLE manual, page 1.4 (TN 8), and 50R manual, page 1.4
        // (TN 9)
        wing_area: Some(m2(16.31)),
        // DMSt, page 1, for the B and the BE. The list does not name the 50R, which is a BLE
        // with another engine.
        dmst_index: Some(123.),
        // OLC, also without the 50R
        olc_handicap: Some(123.),
        ..configuration
    }
}

/// The configuration with the removable tips and winglets.
///
/// It has the polar for 25 m, because no source gives another one. The sink rate is about
/// 4 cm/s lower at low speeds. The difference decreases with speed and disappears at about
/// 180 km/h. The sink rate is higher at very high speeds (BL manual, page 5.6, TN 14, and BLE
/// manual, page 5.8, TN 8).
const fn span_26_6m(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "26-6m",
        name: Some("26.6 m"),
        // The same pages as for 25 m. EASA.A.217, page 14, gives 16.67 m².
        wing_area: Some(m2(16.688)),
        // DMSt, page 1, for the BL and the BLE
        dmst_index: Some(124.),
        // OLC
        olc_handicap: Some(124.),
        // The stall speed is 0.5 to 1 km/h lower (BL manual, page 5.4, TN 14, and BLE manual,
        // page 5.4, TN 8).
        stall_speed: match configuration.stall_speed {
            Some(StallSpeed { speed, mass }) => Some(StallSpeed {
                speed: kmh(speed.as_kilometers_per_hour() - 0.5),
                mass,
            }),
            None => None,
        },
        ..configuration
    }
}

const SEATS: Option<Seats> = Some(Seats::One { arm: None });

/// The fuselage tank without the unusable fuel.
///
/// EASA.A.217, page 19 for the BE, page 24 for the BLE, page 29 for the 50R, and page 33 for
/// the M. One or two wing tanks with 15 L each are an option. Serial numbers 22041, 22044,
/// and 22048 have wing tanks with 20 L each (pages 19 and 34). Technical note 10 permits 12 or
/// 16 L in each wing tank (BLE manual, page 9.A.5).
const fn fuel(consumption_per_hour: Option<f64>) -> Option<Fuel> {
    Some(Fuel {
        capacity: Some(liters(12.5 - 0.4)),
        consumption_per_hour: match consumption_per_hour {
            Some(consumption) => Some(liters(consumption)),
            None => None,
        },
        arm: None,
    })
}

pub(crate) const FAMILY: Family = Family {
    name: "ASW 22",
    presets: &[
        Preset {
            id: "asw-22",
            name: "ASW 22",
            seats: SEATS,
            // ASW 22 maintenance manual, page 32 (TN 3)
            removable_equipment: &[Equipment {
                name: "Oxygen system",
                mass: kg(5.5),
                arm: Some(mm(300.)),
            }],
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(410.)),
            configurations: &[
                PresetConfiguration {
                    // DMSt, page 1
                    dmst_index: Some(119.),
                    // ASW 22 manual, page 15 (TN 3), and EASA.A.217, page 7
                    max_takeoff_mass: Some(kg(750.)),
                    ..asw_22(WING_22M)
                },
                PresetConfiguration {
                    weglide_id: Some(407),
                    // The same pages as for 22 m
                    max_takeoff_mass: Some(kg(650.)),
                    ..asw_22(WING_24M)
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "asw-22-m",
            name: "ASW 22 M",
            alternative_names: &["ASW 22 E"],
            seats: SEATS,
            // EASA.A.217, page 32 (self-launch) and page 33 (engine)
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: fuel(None),
            configurations: &[
                PresetConfiguration {
                    // EASA.A.217, page 35
                    max_takeoff_mass: Some(kg(700.)),
                    // EASA.A.217, page 34
                    vne: m_vne(270.),
                    flaps: flaps(const { &flap_settings(270.) }),
                    ..asw_22_m(WING_22M)
                },
                PresetConfiguration {
                    weglide_id: Some(408),
                    // EASA.A.217, page 35
                    max_takeoff_mass: Some(kg(640.)),
                    vne: m_vne(255.),
                    flaps: flaps(const { &flap_settings(255.) }),
                    ..asw_22_m(WING_24M)
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "asw-22-bl",
            name: "ASW 22 B / BL",
            alternative_names: &["ASW 22 B", "ASW 22 BL"],
            seats: SEATS,
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(459.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(387),
                    ..span_25m(ASW_22_B)
                },
                PresetConfiguration {
                    weglide_id: Some(376),
                    ..span_26_6m(ASW_22_B)
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "asw-22-ble",
            name: "ASW 22 BE / BLE",
            alternative_names: &["ASW 22 BE", "ASW 22 BLE"],
            seats: SEATS,
            // EASA.A.217, pages 17 and 18 for the BE, and pages 22 and 23 for the BLE
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: fuel(None),
            typical_empty_mass: Some(kg(550.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(388),
                    ..span_25m(ASW_22_BE)
                },
                PresetConfiguration {
                    weglide_id: Some(377),
                    ..span_26_6m(ASW_22_BE)
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "asw-22-ble-50r",
            name: "ASW 22 BLE 50R",
            // BE web page, for 26.58 m
            typical_empty_mass: Some(kg(560.)),
            seats: SEATS,
            // EASA.A.217, pages 27 and 28
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            // 50R manual, page 5.10 (TN 9), for climbs at the maximum power. The consumption is
            // 9.7 L/h in cruise flight.
            fuel: fuel(Some(18.)),
            configurations: &[
                // WeGlide does not distinguish the 50R from the BE and the BLE.
                PresetConfiguration {
                    weglide_id: Some(388),
                    ..span_25m(ASW_22_BLE_50R)
                },
                PresetConfiguration {
                    weglide_id: Some(377),
                    ..span_26_6m(ASW_22_BLE_50R)
                },
            ],
            ..Preset::EMPTY
        },
    ],
};
