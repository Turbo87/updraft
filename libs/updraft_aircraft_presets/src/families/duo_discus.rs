use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, Flaps, Fuel, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};
use updraft_units::{PressureAltitude, Speed};

// Sources:
//
// - "Duo Discus manual": Flight Manual Duo Discus, October 1993, revision 6,
//   June 2001
// - "T manual": Flight Manual Duo Discus T, May 2000
// - "X manual": Flight Manual Duo Discus, October 1993, revision 11, September
//   2005. Only the pages that this revision changes were available. Its list of
//   pages says that the other pages that the presets use are the same as in the
//   Duo Discus manual.
// - "XT manual": Flight Manual Duo Discus T, May 2000, revision 12, November
//   2011
// - "XL manual": Flight Manual Duo Discus, October 2007
// - "XLT manual": Flight Manual Duo Discus T, October 2007, revision 3, June
//   2015. Revision 5 of September 2020 was not available. It covers aircraft
//   with the fuselage of the XLT and the wing of the XT.
// - "T maintenance manual": Maintenance Manual Duo Discus T, June 2000
// - "XL maintenance manual": Maintenance Manual Duo Discus, October 2007
// - "XLT maintenance manual": Maintenance Manual Duo Discus T, October 2007,
//   page 6.6.2 without a revision
// - "EASA.A.025": Type certificate data sheet EASA.A.025, issue 08, September
//   2013
// - "EASA.A.074": Type certificate data sheet EASA.A.074, issue 06, October
//   2025
// - "FES product page": Duo Discus FES, Schempp-Hirth, retrieved on 2026-12-17
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-12, which has no page numbers
//
// All flight manuals have the same page numbers. A page number without the name
// of a manual is valid for the flight manuals of all variants that use the
// value.

/// The values that all variants with a flight manual share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        // Page 1.4.3
        wing_area: Some(m2(16.4)),
        // Page 4.5.6.1 (capacity and dump time of the wing tanks), page 4.5.6.3
        // (capacity of the tail tank), page 4.5.6.4 (dump time of the tail tank),
        // page 6.2.5 (arm of the wing tanks), and page 6.2.8 (arm of the tail tank).
        // The tail tank is an option.
        water_tanks: Some(
            const {
                &[
                    WaterTank {
                        name: "Wing",
                        capacity: liters(2. * 99.),
                        dump_time: Some(seconds(300)),
                        arm: Some(mm(65.)),
                    },
                    WaterTank {
                        name: "Tail",
                        capacity: liters(11.),
                        dump_time: Some(seconds(120)),
                        arm: Some(mm(5320.)),
                    },
                ]
            },
        ),
        // Page 2.2, and page 2.2.1 of the manuals with an engine
        vra: Some(kmh(180.)),
        va: Some(kmh(180.)),
        max_winch_launch_speed: Some(kmh(150.)),
        max_aerotow_speed: Some(kmh(180.)),
        max_landing_gear_speed: Some(kmh(180.)),
        // The flaps of the X, XT, XL, and XLT move only together with the airbrakes
        // (page 1.4.1), so the pilot has no flap settings.
        flaps: Some(Flaps::None),
        // Page 2.7
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(45.),
            aft: mm(250.),
        })),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The polar curves for 500 kg and 700 kg. Page 5.3.2.2 of all flight manuals
/// shows the same curve for 700 kg. The manuals of the Duo Discus, X, and XL
/// also show the curve for 500 kg. It becomes much steeper above 160 km/h, so
/// the third point is not at 170 km/h.
const POLAR_500KG: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.55)),
        (kmh(130.), mps(0.98)),
        (kmh(160.), mps(1.65)),
    ],
    kg(500.),
);
const POLAR_700KG: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.65)),
        (kmh(130.), mps(0.84)),
        (kmh(170.), mps(1.43)),
    ],
    kg(700.),
);

/// Page 5.2.2 of all flight manuals gives the stall speed at two masses.
///
/// The presets always use the higher mass, also when the lower mass is closer to
/// the mass of the polar. The speeds at the lower mass are 35 to 45 km/h at
/// 499 kg and 55 km/h at 624 kg. They are too low for the speeds at the higher
/// mass, and the manuals say that the airspeed indication oscillates heavily at
/// the minimum speed.
const fn stall_speed(speed: f64, mass: f64) -> Option<StallSpeed> {
    Some(StallSpeed {
        speed: kmh(speed),
        mass: Some(kg(mass)),
    })
}

const VNE_250_TABLE: [(PressureAltitude, Speed); 9] = [
    (meters(3000.), kmh(241.)),
    (meters(4000.), kmh(229.)),
    (meters(5000.), kmh(217.)),
    (meters(6000.), kmh(205.)),
    (meters(7000.), kmh(194.)),
    (meters(8000.), kmh(183.)),
    (meters(9000.), kmh(172.)),
    (meters(10000.), kmh(162.)),
    (meters(12000.), kmh(141.)),
];

/// The Duo Discus and the X. Page 4.5.7.1 (V<sub>NE</sub>) and page 4.5.3.2
/// (airbrakes).
const fn vne_250(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        vne: Some(Vne {
            speed: kmh(250.),
            constant_up_to: Some(meters(2000.)),
            table: &VNE_250_TABLE,
        }),
        max_airbrake_speed: Some(kmh(250.)),
        ..base(polar)
    }
}

/// The T and the XT. The same pages, but their table ends at 10,000 m.
const TURBO_VNE_250: Option<Vne> = Some(Vne {
    speed: kmh(250.),
    constant_up_to: Some(meters(2000.)),
    table: VNE_250_TABLE.split_at(8).0,
});

/// The wing without the flaps of the later variants.
const fn duo_discus(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        name: Some("Standard tips"),
        // DMSt, page 8
        dmst_index: Some(112.),
        // OLC
        olc_handicap: Some(110.),
        // Page 2.6
        max_takeoff_mass: Some(kg(700.)),
        // The upper end of the range from 58 to 60 km/h
        stall_speed: stall_speed(60., 700.),
        ..vne_250(polar)
    }
}

/// Adds the winglets to a configuration with standard tips.
///
/// The certificates permit the winglets and give no other limits for them
/// (EASA.A.025, page 7, technical note 396-12, and EASA.A.074, page 11, technical
/// note 890-7). The XT manual, page 0.1.4, lists the pages that the winglets
/// change for the T. The limitations and the stall speeds are not in this list.
/// No available source gives a polar of the Duo Discus or the T with winglets, so
/// the polar is the one of the standard tips.
const fn winglets(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "winglets",
        name: Some("Winglets"),
        // DMSt, page 8
        dmst_index: Some(113.),
        // OLC
        olc_handicap: Some(111.),
        ..configuration
    }
}

const DUO_DISCUS_UNPOWERED: PresetConfiguration = PresetConfiguration {
    // Page 2.2. The limit is 150 km/h without technical note 396-5 or
    // modification bulletin 396-10 (EASA.A.025, pages 6 and 7).
    max_aerotow_speed: Some(kmh(180.)),
    // Page 2.3
    min_approach_speed: Some(kmh(100.)),
    ..duo_discus(POLAR_500KG)
};

const DUO_DISCUS_T: PresetConfiguration = PresetConfiguration {
    vne: TURBO_VNE_250,
    // Page 2.3
    min_approach_speed: Some(kmh(105.)),
    ..duo_discus(POLAR_700KG)
};

/// The loading of the variants with the fuselage of 8.62 m.
///
/// The arms of the seats come from the T maintenance manual, page 6.6.2. The
/// maintenance manuals of the Duo Discus, X, and XT were not available. Their
/// fuselages have the same length as the T (page 1.4.3) and the same arms of the
/// trim ballast.
const LOADING: Preset = Preset {
    seats: Some(Seats::Tandem {
        front_arm: Some(mm(-1400.)),
        rear_arm: Some(mm(-290.)),
    }),
    trim_ballast: Some(trim_ballast(-2055.)),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

/// Page 6.2.2. This is the holder below the front instrument panel. A second
/// holder on the right side of the front control stick takes three other plates
/// of 3.9 kg. Their arm is 200 mm behind the arm of this holder. Both holders
/// are options.
const fn trim_ballast(arm: f64) -> TrimBallast {
    TrimBallast {
        name: "Nose",
        max_mass: kg(3. * 3.7),
        piece_mass: Some(kg(3.7)),
        arm: Some(mm(arm)),
    }
}

/// The T, XT, and XLT have the same engine and the same fuel tank.
const TURBO_ENGINE: Option<Engine> = Some(Engine::Sustainer(Drive::Petrol));
const TURBO_FUEL: Option<Fuel> = Some(Fuel {
    // Page 2.4: total minus unusable fuel
    capacity: Some(liters(16.2 - 0.2)),
    // Page 5.3.2.3
    consumption_per_hour: Some(liters(16.)),
    // T maintenance manual and XLT maintenance manual, page 6.6.2
    arm: Some(mm(520.)),
});

/// The values that the X and the XT share. Their wing has winglets, and flaps
/// that move with the airbrakes.
const fn duo_discus_x(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // DMSt, page 8
        dmst_index: Some(113.),
        // OLC
        olc_handicap: Some(112.),
        ..vne_250(polar)
    }
}

/// The values that the XL and the XLT share.
const fn duo_discus_xl(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // DMSt, page 8
        dmst_index: Some(113.),
        // OLC
        olc_handicap: Some(112.),
        // Page 2.6
        max_takeoff_mass: Some(kg(750.)),
        stall_speed: stall_speed(72., 750.),
        // Page 4.5.7.1
        vne: Some(Vne {
            speed: kmh(262.8),
            constant_up_to: Some(meters(2000.)),
            table: const {
                &[
                    (meters(3000.), kmh(253.)),
                    (meters(4000.), kmh(241.)),
                    (meters(5000.), kmh(228.)),
                    (meters(6000.), kmh(215.)),
                    (meters(7000.), kmh(204.)),
                    (meters(8000.), kmh(192.)),
                    (meters(9000.), kmh(180.)),
                    (meters(10000.), kmh(170.)),
                ]
            },
        }),
        // Page 4.5.3.2
        max_airbrake_speed: Some(kmh(262.8)),
        ..base(polar)
    }
}

const DUO_DISCUS_XLT: PresetConfiguration = PresetConfiguration {
    // Page 2.3
    min_approach_speed: Some(kmh(100.)),
    ..duo_discus_xl(POLAR_700KG)
};

/// The loading of the variants with the fuselage of 8.73 m. XL maintenance
/// manual and XLT maintenance manual, page 6.6.2.
const LONG_FUSELAGE_LOADING: Preset = Preset {
    seats: Some(Seats::Tandem {
        front_arm: Some(mm(-1440.)),
        rear_arm: Some(mm(-280.)),
    }),
    trim_ballast: Some(trim_ballast(-2125.)),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "Duo Discus",
    presets: &[
        // The Duo Discus C is the variant from the Czech factory. It has the same
        // limits (EASA.A.025, pages 9 and 10).
        Preset {
            id: "duo-discus",
            name: "Duo Discus",
            alternative_names: &["Duo Discus C"],
            typical_empty_mass: Some(kg(410.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(348),
                    ..DUO_DISCUS_UNPOWERED
                },
                PresetConfiguration {
                    weglide_id: Some(488),
                    ..winglets(DUO_DISCUS_UNPOWERED)
                },
            ],
            ..LOADING
        },
        Preset {
            id: "duo-discus-t",
            name: "Duo Discus T",
            alternative_names: &["Duo Discus Turbo"],
            // T manual, page 1.4.3
            typical_empty_mass: Some(kg(445.)),
            engine: TURBO_ENGINE,
            fuel: TURBO_FUEL,
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(349),
                    ..DUO_DISCUS_T
                },
                PresetConfiguration {
                    weglide_id: Some(489),
                    ..winglets(DUO_DISCUS_T)
                },
            ],
            ..LOADING
        },
        Preset {
            id: "duo-discus-x",
            name: "Duo Discus X",
            typical_empty_mass: Some(kg(410.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(510),
                // EASA.A.025, pages 6 and 7. The certificate is newer than the X
                // manual, which permits only 700 kg (pages 2.6 and 2.15).
                // The certificate does not say which serial numbers have the
                // higher limit.
                max_takeoff_mass: Some(kg(750.)),
                stall_speed: stall_speed(70., 700.),
                // Page 2.3
                min_approach_speed: Some(kmh(95.)),
                ..duo_discus_x(POLAR_500KG)
            }],
            ..LOADING
        },
        Preset {
            id: "duo-discus-xt",
            name: "Duo Discus XT",
            // XT manual, page 1.4.3
            typical_empty_mass: Some(kg(480.)),
            engine: TURBO_ENGINE,
            fuel: TURBO_FUEL,
            configurations: &[PresetConfiguration {
                weglide_id: Some(511),
                // Page 2.6. This limit is standard from serial number 172 and an
                // option for 147, 150, and 151 to 171 (page 0.1.4). It is 700 kg
                // for the other aircraft.
                max_takeoff_mass: Some(kg(750.)),
                stall_speed: stall_speed(72., 750.),
                vne: TURBO_VNE_250,
                // Page 2.3
                min_approach_speed: Some(kmh(100.)),
                ..duo_discus_x(POLAR_700KG)
            }],
            ..LOADING
        },
        Preset {
            id: "duo-discus-xl",
            name: "Duo Discus XL",
            // XL maintenance manual, page 6.6.2
            baggage_arm: Some(mm(1000.)),
            typical_empty_mass: Some(kg(410.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(342),
                // Page 2.3
                min_approach_speed: Some(kmh(95.)),
                ..duo_discus_xl(POLAR_500KG)
            }],
            ..LONG_FUSELAGE_LOADING
        },
        Preset {
            id: "duo-discus-xlt",
            name: "Duo Discus XLT",
            // XLT manual, page 1.4.3
            typical_empty_mass: Some(kg(480.)),
            engine: TURBO_ENGINE,
            fuel: TURBO_FUEL,
            configurations: &[PresetConfiguration {
                weglide_id: Some(343),
                ..DUO_DISCUS_XLT
            }],
            ..LONG_FUSELAGE_LOADING
        },
        // The flight manual was not available. EASA.A.074, pages 13 and 15, gives
        // the same wing area, maximum mass, speeds, and length of the fuselage as
        // the XLT manual. The other values come from the XLT, because both have
        // the same wing and the same fuselage. The trim ballast is not in the
        // preset, because the motor is in the nose.
        Preset {
            id: "duo-discus-fes",
            name: "Duo Discus FES",
            alternative_names: &["Duo Discus XL FES"],
            // FES product page
            typical_empty_mass: Some(kg(500.)),
            // EASA.A.074, page 13
            engine: Some(Engine::Sustainer(Drive::Electric)),
            trim_ballast: None,
            configurations: &[PresetConfiguration {
                weglide_id: Some(552),
                // OLC
                olc_handicap: Some(111.),
                // EASA.A.074, page 15, with the batteries for the motor. The
                // forward limit is 45 mm without them.
                center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                    CenterOfGravityRange {
                        forward: mm(73.),
                        aft: mm(250.),
                    },
                )),
                ..DUO_DISCUS_XLT
            }],
            ..LONG_FUSELAGE_LOADING
        },
    ],
};
