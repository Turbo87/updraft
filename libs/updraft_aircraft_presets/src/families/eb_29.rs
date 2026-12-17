use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "EASA.A.559": Type certificate data sheet EASA.A.559, issue 05, October 2022
// - "EB 29 web page", "EB 29D web page", "EB 29R web page", and "EB 29DR web page":
//   product pages of the variants, Binder Motorenbau, retrieved on 2026-12-14
// - "Engine web page": product page of the engine Solo 2625 02 ZR62, Binder Motorenbau,
//   retrieved on 2026-12-14
// - "aerokurier": test of the EB 29 in aerokurier 11/2009, published on the website of
//   Binder Motorenbau
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-14, which has no page numbers
//
// No flight manual or maintenance manual of the variants was available. The sources do
// not give the arms, the dump times, the switch speeds of the flaps, the approach speed,
// and the maximum airbrake speed.
//
// All variants also have a water tank in the fin (EASA.A.559, pages 5, 11, 22, and 28).
// It is missing, because only aerokurier gives a capacity (8 L for the prototype of the
// EB 29), and no source says if the pilot can dump it in flight.
//
// The two-seat variants EB 29D and EB 29DR are in this family, because they have the
// wings of the single-seat variants EB 29 and EB 29R.
//
// The EB 29DE, a two-seat variant with an electric engine, has no preset. On 2026-12-14,
// the DMSt list, the OLC list, WeGlide, and FlarmNet did not contain it.

/// The polar of the EB 29 and the EB 29D with 28.3 m. The R wing uses it too.
const POLAR_28_3M: Polar = Polar::from_coefficients((0.62, -0.74, 0.55), kg(700.));

const fn flap(name: &'static str, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: Some(kmh(max_speed)),
    }
}

const fn flaps(settings: &'static [FlapSetting]) -> Option<Flaps> {
    Some(Flaps::Settings {
        reference_mass: None,
        settings,
    })
}

/// The certificate does not say how the speed decreases with altitude.
const fn vne(speed: f64) -> Option<Vne> {
    Some(Vne {
        speed: kmh(speed),
        constant_up_to: None,
        table: &[],
    })
}

const fn center_of_gravity_limits(forward: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(400.),
    }))
}

/// The speed limits that all variants share.
///
/// EASA.A.559, page 6 for the EB 29, page 12 for the EB 29D, page 23 for the EB 29R, and
/// page 29 for the EB 29DR.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        vra: Some(kmh(180.)),
        va: Some(kmh(180.)),
        max_aerotow_speed: Some(kmh(170.)),
        max_landing_gear_speed: Some(kmh(180.)),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The values that the EB 29 and the EB 29D share with all spans.
///
/// The limits come from the same pages of EASA.A.559 as in [`base()`].
const fn eb_29(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        vne: vne(280.),
        flaps: flaps(
            const {
                &[
                    flap("-2", 280.),
                    flap("-1", 280.),
                    flap("0", 280.),
                    flap("+1", 180.),
                    flap("+2", 180.),
                    flap("L", 140.),
                ]
            },
        ),
        ..base(polar)
    }
}

const SPAN_25_3M: PresetConfiguration = PresetConfiguration {
    id: "25-3m",
    name: Some("25.3 m"),
    // EASA.A.559, page 5 for the EB 29 and page 11 for the EB 29D
    wing_area: Some(m2(15.4)),
    ..eb_29(Polar::from_coefficients((0.55, -0.63, 0.54), kg(700.)))
};

const SPAN_28_3M: PresetConfiguration = PresetConfiguration {
    id: "28-3m",
    name: Some("28.3 m"),
    // EASA.A.559, page 5 for the EB 29 and page 11 for the EB 29D
    wing_area: Some(m2(16.5)),
    stall_speed: STALL_SPEED,
    ..eb_29(POLAR_28_3M)
};

/// aerokurier, page 67, minimum speed of the prototype of the EB 29 with 28.3 m or
/// 29.3 m. The table does not give the mass or the flap setting. The EB 29D has the same
/// wing. The configurations with 25.3 m have no stall speed, because the test does not
/// cover this span.
const STALL_SPEED: Option<StallSpeed> = Some(StallSpeed {
    speed: kmh(74.),
    mass: None,
});

const fn single_seater(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        weglide_id: Some(369),
        // EASA.A.559, page 6. The certificate does not permit winch launches.
        max_takeoff_mass: Some(kg(900.)),
        center_of_gravity_limits: center_of_gravity_limits(300.),
        // EB 29 web page: outer wings and inner wings. The page does not say if they dump
        // together. The prototype had 2 × 60 L in the inner wings (aerokurier, page 67).
        water_tanks: Some(
            const {
                &[WaterTank {
                    name: "Wing",
                    capacity: liters(2. * 50. + 2. * 45.),
                    dump_time: None,
                    arm: None,
                }]
            },
        ),
        // DMSt, page 1
        dmst_index: Some(128.),
        // OLC
        olc_handicap: Some(127.),
        ..configuration
    }
}

const fn two_seater(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        weglide_id: Some(370),
        // EASA.A.559, page 12. The page names the winch launch as a launch method, but says
        // "not certified" instead of a maximum speed for it.
        max_takeoff_mass: Some(kg(850.)),
        center_of_gravity_limits: center_of_gravity_limits(240.),
        // EB 29D web page. The inner wings have no water tanks.
        water_tanks: Some(
            const {
                &[WaterTank {
                    name: "Wing",
                    capacity: liters(2. * 50.),
                    dump_time: None,
                    arm: None,
                }]
            },
        ),
        // DMSt, page 1
        dmst_index: Some(127.),
        // OLC
        olc_handicap: Some(127.),
        ..configuration
    }
}

/// The values that the EB 29R and the EB 29DR share.
///
/// No source gives a polar or a stall speed for the R wing. **The polar is only an
/// approximation.** It is the polar of the EB 29 with 28.3 m at the same wing loading. This
/// is an exception to the rule that a configuration does not use the polar of another span.
///
/// - The R wing has a span of 28 m, a smaller area, and another airfoil. Its real sink
///   rates are different, and probably lower at high speeds.
/// - The EB 29 web page (28.3 m) and the EB 29R web page give the same best glide ratio of
///   about 66.
/// - The previous built-in polar of the EB 29R is not better. It had the coefficients of the
///   EB 28 with 28 m, and higher sink rates than the EB 29 at the same mass. The DMSt list
///   and the OLC list rate the EB 29R higher than the EB 29.
const R_WING: PresetConfiguration = PresetConfiguration {
    id: "default",
    // EASA.A.559, page 22 for the EB 29R and page 28 for the EB 29DR
    wing_area: Some(m2(14.9)),
    // EASA.A.559, page 23 for the EB 29R and page 29 for the EB 29DR
    max_takeoff_mass: Some(kg(850.)),
    vne: vne(270.),
    flaps: flaps(&[
        flap("-3", 270.),
        flap("-2", 270.),
        flap("-1", 270.),
        flap("0", 270.),
        flap("+1", 180.),
        flap("+2", 180.),
        flap("L", 140.),
    ]),
    // DMSt, page 1
    dmst_index: Some(129.),
    // OLC
    olc_handicap: Some(128.),
    ..base(Polar {
        reference_mass: kg(700. / 16.5 * 14.9),
        ..POLAR_28_3M
    })
};

/// The engine of all variants. EASA.A.559, pages 5 and 6 for the EB 29, pages 11 and 12 for
/// the EB 29D, pages 22 and 23 for the EB 29R, and pages 28 and 29 for the EB 29DR.
const ENGINE: Option<Engine> = Some(Engine::SelfLaunch(Drive::Petrol));

/// The fuel in the fuselage tank, minus 1 L of unusable fuel.
const fn fuel(fuselage_tank: f64) -> Option<Fuel> {
    Some(Fuel {
        capacity: Some(liters(fuselage_tank - 1.)),
        // Engine web page. The pages of the other versions of the Solo 2625 02 give the
        // same value.
        consumption_per_hour: Some(liters(24.5)),
        arm: None,
    })
}

pub(crate) const FAMILY: Family = Family {
    name: "EB 29",
    presets: &[
        Preset {
            id: "eb-29",
            name: "EB 29",
            seats: Some(Seats::One { arm: None }),
            engine: ENGINE,
            // EASA.A.559, page 6. Two wing tanks of 11 L each are an option.
            fuel: fuel(24.),
            typical_empty_mass: Some(kg(580.)),
            configurations: &[
                single_seater(SPAN_25_3M),
                single_seater(SPAN_28_3M),
                single_seater(PresetConfiguration {
                    id: "29-3m",
                    name: Some("29.3 m"),
                    // EASA.A.559, page 5
                    wing_area: Some(m2(16.8)),
                    stall_speed: STALL_SPEED,
                    ..eb_29(Polar::from_coefficients((0.56, -0.59, 0.47), kg(700.)))
                }),
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "eb-29d",
            name: "EB 29D",
            // EB 29D web page, for 28.3 m
            typical_empty_mass: Some(kg(580.)),
            seats: Some(Seats::Tandem {
                front_arm: None,
                rear_arm: None,
            }),
            engine: ENGINE,
            // EASA.A.559, page 12. Two wing tanks of 18 L each are an option.
            fuel: fuel(20.),
            configurations: &[two_seater(SPAN_25_3M), two_seater(SPAN_28_3M)],
            ..Preset::EMPTY
        },
        Preset {
            id: "eb-29r",
            name: "EB 29R",
            seats: Some(Seats::One { arm: None }),
            engine: ENGINE,
            // EASA.A.559, page 23. A second fuselage tank of 5 L is an option.
            fuel: fuel(23.),
            typical_empty_mass: Some(kg(614.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(372),
                // EASA.A.559, page 23. The certificate does not permit winch launches.
                center_of_gravity_limits: center_of_gravity_limits(300.),
                // EB 29R web page: inner wings and outer wings. The page does not say if
                // they dump together.
                water_tanks: Some(
                    const {
                        &[WaterTank {
                            name: "Wing",
                            capacity: liters(2. * 48. + 2. * 35.),
                            dump_time: None,
                            arm: None,
                        }]
                    },
                ),
                ..R_WING
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "eb-29dr",
            name: "EB 29DR",
            // EB 29DR web page
            typical_empty_mass: Some(kg(615.)),
            seats: Some(Seats::Tandem {
                front_arm: None,
                rear_arm: None,
            }),
            engine: ENGINE,
            // EASA.A.559, page 29. A second fuselage tank of 5 L is an option.
            fuel: fuel(20.),
            configurations: &[PresetConfiguration {
                weglide_id: Some(371),
                // EASA.A.559, page 29
                max_winch_launch_speed: Some(kmh(140.)),
                // EASA.A.559, page 30, with the optional smaller horizontal tail HLW2020.
                // The forward limit is 240 mm with the original tail.
                center_of_gravity_limits: center_of_gravity_limits(255.),
                // EB 29DR web page. The inner wings have no water tanks.
                water_tanks: Some(
                    const {
                        &[WaterTank {
                            name: "Wing",
                            capacity: liters(2. * 35.),
                            dump_time: None,
                            arm: None,
                        }]
                    },
                ),
                ..R_WING
            }],
            ..Preset::EMPTY
        },
    ],
};
