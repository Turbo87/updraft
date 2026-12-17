use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, Vne, WaterTank,
};

// Sources:
//
// - "3T manual": Provisional Flight Manual Nimbus-3T, February 1985. It contains
//   only the pages that replace or supplement pages of the Nimbus-3/24.5 manual.
// - "LBA 286 Nimbus-3" and "LBA 286 24.5": Type certificate data sheet LBA 286,
//   parts Nimbus-3 and Nimbus-3/24.5, issue 15, September 1990. The page numbers
//   include the title page.
// - "LBA 831": Type certificate data sheet LBA 831, Nimbus-3T, issue 2, September
//   1990. The page numbers include the title page.
// - "Johnson report": Richard H. Johnson, A Flight Test Evaluation of the Nimbus 3,
//   Soaring, December 1982
// - "Marsden report": D. J. Marsden, Winglets for Sailplanes, Technical Soaring,
//   volume XV, number 4
// - "BGA sheet": BGA glider data sheet Nimbus 3 (single seat) and 3T, May 2002. The
//   British Gliding Association (BGA) made it from the manual.
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-14, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// No manual of the Nimbus-3 and the Nimbus-3/24.5 was available. The available
// sources do not give the stall speed, the approach speed, and the maximum airbrake
// speed. The Johnson report gives the best speeds for the flap settings, but only as
// calibrated airspeeds of one aircraft, so the switch speeds are empty. The 3T manual
// gives an arm of -1700 mm for trim ballast in the fuselage nose (page 13e), but not
// its maximum mass.
//
// The preset "Nimbus 3" contains the Nimbus-3, which only has 22.9 m, and the
// Nimbus-3/24.5. Technical note 286-17 converts the first variant into the second
// one (LBA 286 Nimbus-3, page 4). The limits are the ones of the Nimbus-3/24.5.
//
// The DMSt list, the OLC list, and WeGlide also contain a Nimbus 3M with 25.5 m. It
// has no preset, because the type certificates do not contain it.
//
// The two-seat variants are in the Nimbus 3D family. They have another fuselage and
// another wing area.

/// The polar for 22.9 m. Johnson report, page 4, figure 7, with the best flap
/// setting at each speed.
const POLAR_22_9M: Polar = Polar::from_points(
    [
        (kmh(85.), mps(0.48)),
        (kmh(130.), mps(0.95)),
        (kmh(170.), mps(1.74)),
    ],
    lb(1055.),
);

/// The polar for 24.5 m. Marsden report, page 121, figure 1, which shows a
/// measurement of the DFVLR in August 1982. The points are on the best curve at each
/// speed.
///
/// The Johnson report, page 3, figure 6, has a measurement for the same span with a
/// similar result.
const POLAR_24_5M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.45)),
        (kmh(130.), mps(0.89)),
        (kmh(170.), mps(1.7)),
    ],
    kg(493.),
);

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

/// The values that all configurations share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // LBA 286 24.5, page 3, and LBA 831, page 4. The Nimbus-3 has 200 km/h
        // for both speeds (LBA 286 Nimbus-3, page 3).
        vra: Some(kmh(190.)),
        va: Some(kmh(190.)),
        // LBA 286 24.5, page 3, and LBA 831, page 4
        max_winch_launch_speed: Some(kmh(150.)),
        max_aerotow_speed: Some(kmh(180.)),
        max_landing_gear_speed: Some(kmh(180.)),
        // LBA 286 24.5, page 4, and LBA 831, page 4, for aircraft that can have the tips
        // for 25.5 m. This aft limit is also valid for the shorter spans of these
        // aircraft. The other aircraft have 400 mm, and the Nimbus-3 has 390 mm (LBA
        // 286 Nimbus-3, page 3).
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(270.),
            aft: mm(385.),
        })),
        // 3T manual, page 19 (capacity of the outer tanks and arm), and Johnson report,
        // pages 3 and 4 (measured capacity and dump time of the inner tanks with closed
        // filler caps).
        //
        // The pilot must fill the outer tanks first and dump the inner tanks first. For
        // structural reasons, the pilot cannot use the full capacity of the inner tanks
        // (3T manual, pages 19 and 20). The manual does not print a limit for them.
        //
        // The outer tanks of the aircraft in the Johnson report, serial number 19, had
        // only 112 L.
        water_tanks: Some(
            const {
                &[
                    WaterTank {
                        name: "Wing inner",
                        capacity: liters(160.),
                        dump_time: Some(seconds(215)),
                        arm: Some(mm(196.)),
                    },
                    WaterTank {
                        name: "Wing outer",
                        capacity: liters(2. * 84.),
                        dump_time: None,
                        arm: Some(mm(196.)),
                    },
                ]
            },
        ),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The values that the configurations with 22.9 m and 24.5 m share.
const fn up_to_24_5m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // LBA 286 24.5, page 3, and LBA 831, page 4. Aircraft that can have the tips for
        // 25.5 m do not have setting S.
        flaps: flaps(
            const {
                &[
                    flap("S", 270.),
                    flap("-2", 270.),
                    flap("-1", 270.),
                    flap("0", 160.),
                    flap("+1", 160.),
                    flap("+2", 160.),
                    flap("L", 160.),
                ]
            },
        ),
        // 3T manual, page 14. The Nimbus 3 has the same wing and the same V<sub>NE</sub>
        // (LBA 286 24.5, page 3).
        vne: Some(Vne {
            speed: kmh(270.),
            constant_up_to: Some(feet(10000.)),
            table: const {
                &[
                    (feet(13000.), kt(142.)),
                    (feet(16500.), kt(134.)),
                    (feet(20000.), kt(127.)),
                    (feet(23000.), kt(120.)),
                    (feet(26000.), kt(114.)),
                    (feet(29500.), kt(106.)),
                    (feet(33000.), kt(101.)),
                    (feet(39500.), kt(87.)),
                ]
            },
        }),
        ..base(polar)
    }
}

/// The wing with 22.9 m.
const SPAN_22_9M: PresetConfiguration = PresetConfiguration {
    id: "22-9m",
    name: Some("22.9 m"),
    // Johnson report, page 5, measured
    wing_area: Some(m2(16.28)),
    // LBA 286 24.5, page 3, and LBA 831, page 4
    max_takeoff_mass: Some(kg(750.)),
    ..up_to_24_5m(POLAR_22_9M)
};

/// The wing with 24.5 m.
const SPAN_24_5M: PresetConfiguration = PresetConfiguration {
    id: "24-5m",
    name: Some("24.5 m"),
    // Johnson report, page 5, measured
    wing_area: Some(m2(16.76)),
    // DMSt, page 1
    dmst_index: Some(121.),
    // OLC
    olc_handicap: Some(121.),
    ..up_to_24_5m(POLAR_24_5M)
};

/// The wing with 25.5 m.
///
/// No source gives a polar or a wing area for this span. **The polar is only an
/// approximation.** It is the polar for 24.5 m at the same mass. This is an exception
/// to the rule that a configuration does not use the polar of another span. The real
/// sink rates are probably a little lower at low speeds.
const SPAN_25_5M: PresetConfiguration = PresetConfiguration {
    id: "25-5m",
    name: Some("25.5 m"),
    // DMSt, page 1
    dmst_index: Some(122.),
    // OLC
    olc_handicap: Some(122.),
    // LBA 286 24.5, page 4, and LBA 831, page 4
    max_takeoff_mass: Some(kg(750.)),
    // LBA 286 24.5, page 3, and LBA 831, page 4. Setting S is not available.
    flaps: flaps(
        const {
            &[
                flap("-2", 270.),
                flap("-1", 270.),
                flap("0", 160.),
                flap("+1", 160.),
                flap("+2", 160.),
                flap("L", 160.),
            ]
        },
    ),
    // LBA 286 24.5, page 3, and LBA 831, page 4. No available source says how the speed
    // decreases with altitude for this span.
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: None,
        table: &[],
    }),
    ..base(POLAR_24_5M)
};

/// 3T manual, page 18. The BGA sheet gives the same arm for both variants.
const SEATS: Option<Seats> = Some(Seats::One {
    arm: Some(mm(-596.)),
});

pub(crate) const FAMILY: Family = Family {
    name: "Nimbus 3",
    presets: &[
        Preset {
            id: "nimbus-3",
            name: "Nimbus 3",
            seats: SEATS,
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(396.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(422),
                    // DMSt, page 1
                    dmst_index: Some(119.),
                    // OLC. The list gives 120 with winglets.
                    olc_handicap: Some(119.),
                    ..SPAN_22_9M
                },
                PresetConfiguration {
                    weglide_id: Some(409),
                    // LBA 286 24.5, page 3. The limit is 750 kg with the optional technical
                    // note 286-20 (page 5) or with the optional tips for 25.5 m (page 4).
                    max_takeoff_mass: Some(kg(700.)),
                    ..SPAN_24_5M
                },
                PresetConfiguration {
                    weglide_id: Some(402),
                    ..SPAN_25_5M
                },
            ],
            ..Preset::EMPTY
        },
        Preset {
            id: "nimbus-3t",
            name: "Nimbus 3T",
            // 3T manual, page 17, for 24.5 m. The manual gives no value for 25.5 m.
            typical_empty_mass: Some(kg(444.)),
            seats: SEATS,
            // LBA 831, pages 2 and 3
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // 3T manual, page 13a
                capacity: Some(liters(17.5)),
                consumption_per_hour: None,
                // 3T manual, page 18
                arm: Some(mm(270.)),
            }),
            configurations: &[
                // The DMSt list, the OLC list, and WeGlide do not contain the 3T with this
                // span.
                SPAN_22_9M,
                PresetConfiguration {
                    weglide_id: Some(410),
                    // LBA 831, page 4
                    max_takeoff_mass: Some(kg(750.)),
                    ..SPAN_24_5M
                },
                PresetConfiguration {
                    weglide_id: Some(404),
                    ..SPAN_25_5M
                },
            ],
            ..Preset::EMPTY
        },
    ],
};
