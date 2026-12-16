use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Equipment, Family, FlapSetting, Flaps,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "18w manual": Flight Manual LS 6-18w, December 1994, edition 1, French
//   translation of the German edition of March 1994
// - "TN 6001": Technical note 6001, November 1985, with changed pages of the flight
//   manual LS 6
// - "TN 6005": Technical note 6005, April 1986, fin tank of the LS 6-a
// - "TN 6010": Technical note 6010, January 1987, with changed pages of the flight
//   manuals LS 6 and LS 6-a
// - "TN 6015": Technical note 6015, February 1988, with changed pages of the flight
//   manuals LS 6 and LS 6-a
// - "TN 6020": Technical note 6020, April 1992, with changed pages of the flight
//   manuals LS 6-a and LS 6-b
// - "TN 6024": Technical note 6024, February 1992, with changed pages of the
//   maintenance manual LS 6-c
// - "TN 6027": Technical note 6027, January 1993, with changed pages of the flight
//   manual LS 6-c
// - "TN 6031" and "TN 6032": Technical notes 6031 and 6032, July 1994, conversion
//   of the LS 6-c into the LS 6-c18 and the LS 6-18w
// - "TN 6041": Technical note 6041, January 2017, 15 m winglets for the LS 6-c,
//   -c18, and -18w
// - "TN 6043": Technical note 6043, June 2021, neo winglets for the LS 6-b
// - "EASA.A.095": Type certificate data sheet EASA.A.095, issue 13, March 2026
// - "G83EU": FAA type certificate data sheet G83EU for the LS 6-c, revision 3,
//   February 2023
// - "LBA 357": German type certificate data sheet 357, variant LS 6-c, issue 2,
//   August 2001
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// Only the 18w manual was available as a complete flight manual. For the other
// variants, the technical notes contain some of its pages. The page number of such
// a page is the one of the manual, not the one of the technical note.
//
// The LS 6-c18 and the LS 6-18w are the LS 6-c with other water bags, 18 m tips, a
// larger extension of the airbrakes, and another trim setting (TN 6031 and TN
// 6032). The LS 6-18w also has winglets for 15 m. Values of the 18w manual for the
// unchanged parts are therefore also valid for the other two.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The DMSt list, the OLC list, and WeGlide do not distinguish the variants.

/// The polar for 15 m. No available source gives another one. All variants have
/// the same span and wing area at 15 m (EASA.A.095, pages 61, 65, 69, 73, 77, and
/// 81).
const POLAR_15M: Polar = Polar::from_coefficients((1.3, -1.93, 1.31), kg(346.));

/// The polar for 18 m. 18w manual, page 5.4, for the wing loading of 33 kg/m². The
/// page names the LS 6-18w and the LS 6-c18.
const POLAR_18M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.52)),
        (kmh(130.), mps(0.9)),
        (kmh(170.), mps(1.65)),
    ],
    kg(33. * 11.417),
);

/// The flap settings -5, 0, +5, +10, and L (+15).
///
/// `max_speeds` contains the speeds of -5, 0, +5 and +10, and L. The 18w manual,
/// page 4.24, does not give one speed range for each setting. It recommends +5 or
/// +10 for thermals, and 0 to -5 from the best glide up to 190 km/h. The switch
/// speeds are therefore missing.
const fn flap_settings(max_speeds: [Option<f64>; 4]) -> [FlapSetting; 5] {
    const fn setting(name: &'static str, max_speed: Option<f64>) -> FlapSetting {
        FlapSetting {
            name,
            switch_speed: None,
            max_speed: match max_speed {
                Some(speed) => Some(kmh(speed)),
                None => None,
            },
        }
    }

    let [minus_5, neutral, positive, landing] = max_speeds;
    [
        setting("-5", minus_5),
        setting("0", neutral),
        setting("+5", positive),
        setting("+10", positive),
        setting("L", landing),
    ]
}

/// The names and the index values for the 15 m tips of all variants.
const fn span_15m() -> PresetConfiguration {
    PresetConfiguration {
        id: "15m",
        name: Some("15 m"),
        weglide_id: Some(32),
        // EASA.A.095, pages 61, 65, 69, 73, 77, and 81
        wing_area: Some(m2(10.5)),
        // DMSt, page 3
        dmst_index: Some(111.),
        // OLC
        olc_handicap: Some(111.),
        ..PresetConfiguration::with_polar(POLAR_15M)
    }
}

/// Replaces the 15 m tips with the original winglets ("Wolfsohren"). No source
/// gives another wing area, stall speed, or polar.
const fn with_winglets(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "15m-winglets",
        name: Some("15 m winglets"),
        weglide_id: Some(524),
        // DMSt, page 3
        dmst_index: Some(112.),
        // OLC
        olc_handicap: Some(111.),
        ..configuration
    }
}

/// Replaces the 15 m tips with the neo winglets.
///
/// TN 6041 calls them "15m Dillinger Winglets". It does not change the pages with
/// the limits. TN 6043 keeps the maximum takeoff mass of the LS 6-b and reduces
/// the maximum mass of the non-lifting parts by 13 kg. Its additional placard for
/// the limits contains only the cockpit loads. The changed manual pages were not
/// available. The notes give no other wing area, stall speed, or polar.
const fn with_neo_winglets(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "15m-neo",
        name: Some("15 m neo"),
        weglide_id: Some(33),
        // DMSt, page 3
        dmst_index: Some(112.),
        // OLC
        olc_handicap: Some(112.),
        ..configuration
    }
}

/// Replaces the 15 m tips with the 17.5 m tips of the LS 6-c.
///
/// The 18 m tips are the 17.5 m tips with added winglets (TN 6031 and TN 6032). No
/// source gives a polar for 17.5 m, so this configuration uses the polar for 18 m.
const fn with_17_5m_tips(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "17-5m",
        name: Some("17.5 m"),
        weglide_id: Some(102),
        polar: POLAR_18M,
        // EASA.A.095, page 73. The exact span is 17.6 m.
        wing_area: Some(m2(11.31)),
        // DMSt, page 2
        dmst_index: Some(116.),
        // OLC
        olc_handicap: Some(115.),
        ..configuration
    }
}

/// Replaces the 15 m tips with the 18 m tips of the LS 6-c18 and the LS 6-18w.
const fn with_18m_tips(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "18m",
        name: Some("18 m"),
        weglide_id: Some(98),
        polar: POLAR_18M,
        // 18w manual, page 1.4, and EASA.A.095, pages 77 and 81
        wing_area: Some(m2(11.417)),
        // DMSt, page 2
        dmst_index: Some(117.),
        // OLC
        olc_handicap: Some(116.),
        ..configuration
    }
}

/// Adds the limits that all variants share. EASA.A.095, pages 61, 65, 69, 73, 74,
/// 78, and 82, and 18w manual, pages 2.4, 2.8, and 2.10.
const fn with_common_limits(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        max_takeoff_mass: Some(kg(525.)),
        max_winch_launch_speed: Some(kmh(140.)),
        // The diagram of the 18w manual is narrower. Its forward limit is 250 mm only at
        // 525 kg and moves back to 266 mm at about 375 kg. Its aft limit is 400 mm up to
        // 422 kg, and 363 mm at 525 kg, or 393 mm with the tail tank.
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(250.),
            aft: mm(400.),
        })),
        ..configuration
    }
}

/// The LS 6, LS 6-a, and LS 6-b with standard tips. EASA.A.095, pages 61, 65, and
/// 69, which do not give a speed for flap 0.
const FIRST_WING: PresetConfiguration = PresetConfiguration {
    vra: Some(kmh(200.)),
    va: Some(kmh(200.)),
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: None,
        table: &[],
    }),
    max_aerotow_speed: Some(kmh(200.)),
    max_landing_gear_speed: Some(kmh(270.)),
    flaps: Some(Flaps::Settings {
        reference_mass: None,
        settings: &flap_settings([Some(270.), None, Some(200.), Some(160.)]),
    }),
    ..with_common_limits(span_15m())
};

/// The LS 6 and LS 6-a with standard tips.
const fn ls_6(water_tanks: &'static [WaterTank]) -> PresetConfiguration {
    PresetConfiguration {
        water_tanks: Some(water_tanks),
        // TN 6010, page 4-11 of the LS 6 and page 4-12 of the LS 6-a
        min_approach_speed: Some(kmh(90.)),
        // TN 6010, page 4-12 of the LS 6 and page 4-13 of the LS 6-a
        vne: Some(Vne {
            speed: kmh(270.),
            constant_up_to: Some(meters(2000.)),
            table: &[],
        }),
        ..FIRST_WING
    }
}

const LS_6_B: PresetConfiguration = PresetConfiguration {
    water_tanks: Some(LS_6_B_WATER_TANKS),
    ..FIRST_WING
};

/// The LS 6 and LS 6-a with the optional winglets of the supplemental type
/// certificate 10034286. This certificate was not available, so the limits are
/// missing.
const fn ls_6_winglets(water_tanks: &'static [WaterTank]) -> PresetConfiguration {
    PresetConfiguration {
        water_tanks: Some(water_tanks),
        flaps: Some(Flaps::Settings {
            reference_mass: None,
            settings: const { &flap_settings([None; 4]) },
        }),
        ..with_winglets(span_15m())
    }
}

/// Adds the stall speed for flap L, 360 kg, and retracted airbrakes. 18w manual,
/// pages 4.24 and 5.3.
///
/// This is the upper end of the range from 67 to 75 km/h. The manual does not give
/// separate speeds for each span.
const fn with_stall_speed(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        stall_speed: Some(StallSpeed {
            speed: kmh(75.),
            mass: Some(kg(360.)),
        }),
        ..configuration
    }
}

const LS_6_C: PresetConfiguration = PresetConfiguration {
    water_tanks: Some(&[
        // TN 6024, page 1-1 of the maintenance manual. Wing tanks with 2 × 50 L are an
        // option. The tail tank is also an option, with 5.5 L or with 4 L and a battery
        // box. Arm of the wing tanks: G83EU, page 2.
        WaterTank {
            arm: Some(mm(210.)),
            ..tank("Wing", 2. * 75., None)
        },
        LS_6_C_TAIL_TANK,
    ]),
    // TN 6027, page 2-3
    min_approach_speed: Some(kmh(90.)),
    // TN 6027, page 2-3, and LBA 357. EASA.A.095, page 73, gives higher limits: 200
    // km/h for VRA, VA, aerotow, and flaps +5 and +10, and 160 km/h for flap L. These
    // are the limits of the LS 6-b.
    vra: Some(kmh(190.)),
    va: Some(kmh(190.)),
    max_aerotow_speed: Some(kmh(190.)),
    flaps: Some(Flaps::Settings {
        reference_mass: None,
        settings: &flap_settings([Some(270.), Some(270.), Some(190.), Some(150.)]),
    }),
    // TN 6027, page 2-3
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: Some(meters(2000.)),
        table: &[],
    }),
    // LBA 357, and EASA.A.095, page 73
    max_landing_gear_speed: Some(kmh(270.)),
    // G83EU, page 1
    max_airbrake_speed: Some(kmh(270.)),
    ..with_stall_speed(with_common_limits(span_15m()))
};

/// The LS 6-c18 and LS 6-18w with standard 15 m tips. The page numbers are valid
/// for the 18w manual. EASA.A.095, pages 77, 78, 81, and 82, gives the same limits
/// for both variants.
const fn ls_6_18(water_tanks: &'static [WaterTank]) -> PresetConfiguration {
    PresetConfiguration {
        water_tanks: Some(water_tanks),
        // Page 2.7
        min_approach_speed: Some(kmh(90.)),
        // Pages 2.3 and 2.4
        vra: Some(kmh(190.)),
        va: Some(kmh(190.)),
        max_aerotow_speed: Some(kmh(190.)),
        flaps: Some(Flaps::Settings {
            reference_mass: None,
            settings: const { &flap_settings([Some(280.), Some(280.), Some(190.), Some(150.)]) },
        }),
        // Page 2.3. A constant true airspeed above 2000 m repeats the table.
        vne: Some(Vne {
            speed: kmh(280.),
            constant_up_to: Some(meters(2000.)),
            table: &[],
        }),
        // Page 2.5. The flap setting limits the extension of the airbrakes. They extend
        // fully only with flap L.
        max_landing_gear_speed: Some(kmh(280.)),
        max_airbrake_speed: Some(kmh(280.)),
        ..with_stall_speed(with_common_limits(span_15m()))
    }
}

const fn tank(name: &'static str, capacity: f64, dump_time: Option<u64>) -> WaterTank {
    WaterTank {
        name,
        capacity: liters(capacity),
        dump_time: match dump_time {
            Some(time) => Some(seconds(time)),
            None => None,
        },
        arm: None,
    }
}

/// TN 6015, page 2-4 (capacity), and TN 6001, page 3-9 (dump time, the upper end of
/// the range from 3 to 4 minutes).
///
/// The older page 3-8 of TN 6001 gives 140 to 160 L, and the dump time is valid for
/// 160 L.
const LS_6_WATER_TANKS: &[WaterTank] = &[tank("Wing", 140., Some(240))];

/// TN 6020, pages 1-7 (capacities) and 3-9 (dump time of the wing tanks, the upper
/// end of the range from 3 to 4 minutes).
///
/// The tail tank is an option. A tank with 4.1 L and a battery box is another
/// option. TN 6005 gives only an upper limit for the dump time of the tail tank. The
/// limit of 160 kg for the water in the wing (page 1-5) is higher than the capacity.
const LS_6_A_WATER_TANKS: &[WaterTank] =
    &[tank("Wing", 140., Some(240)), tank("Tail", 5.5, Some(90))];

/// TN 6020, page 4-20.
///
/// The tail tank is an option. A tank with 4.1 L and a battery box is another
/// option. The LS 6-a has the same tail tank (drawing 1BR-82 in TN 6005 and TN
/// 6020), so its dump time is valid here. The wing tanks have other valves, and no
/// source gives their dump time.
const LS_6_B_WATER_TANKS: &[WaterTank] = &[tank("Wing", 160., None), tank("Tail", 5.5, Some(90))];

/// The tail tank of the LS 6-c, -c18, and -18w. TN 6024, pages 1-1 (capacity) and
/// 14-10 (upper limit of the dump time) of the maintenance manual LS 6-c. The
/// conversion into the other two variants does not change this tank.
const LS_6_C_TAIL_TANK: WaterTank = tank("Tail", 5.5, Some(90));

/// TN 6031 (wing tanks). The tail tank is an option. The wing tanks are not the ones
/// of the LS 6-c, so the arm in G83EU is not valid here.
const LS_6_C18_WATER_TANKS: &[WaterTank] = &[tank("Wing", 2. * 50., None), LS_6_C_TAIL_TANK];

/// 18w manual, page 4.17 (wing tanks) and page 4.21 (capacity of the tail tank).
///
/// The tail tank is an option. A tank with 4.1 L and a battery box is another
/// option. An LS 6-c that was converted into an LS 6-18w has smaller wing tanks with
/// about 2 × 70 L (TN 6032). The arm in G83EU is only valid for the wing tanks of the
/// LS 6-c.
const LS_6_18W_WATER_TANKS: &[WaterTank] = &[tank("Wing", 150., Some(240)), LS_6_C_TAIL_TANK];

/// The LS 6, -a, and -b have no arms. G83EU does not contain them, and their fuselage
/// is 0.14 m shorter than the one of the LS 6-c (EASA.A.095, pages 61, 65, 69, and 73).
const SAILPLANE: Preset = Preset {
    // EASA.A.095, pages 60, 64, 68, 72, 77, and 81
    seats: Some(Seats::One { arm: None }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

/// The loading of the LS 6-c, -c18, and -18w.
///
/// The arms come from G83EU, page 1, for the LS 6-c. The conversion into the other two
/// variants does not change the fuselage (TN 6031 and TN 6032).
const LS_6_C_LOADING: Preset = Preset {
    seats: Some(Seats::One {
        arm: Some(mm(-615.)),
    }),
    baggage_arm: Some(mm(200.)),
    // 18w manual, pages 2.12 and 4.14 (mass and number)
    trim_ballast: Some(TrimBallast {
        arm: Some(mm(-1650.)),
        ..trim_ballast(2.45)
    }),
    ..SAILPLANE
};

/// Three weights in front of the rudder pedals.
const fn trim_ballast(piece_mass: f64) -> TrimBallast {
    TrimBallast {
        name: "Nose",
        max_mass: kg(3. * piece_mass),
        piece_mass: Some(kg(piece_mass)),
        arm: None,
    }
}

/// TN 6015, page 2-4 of the flight manuals LS 6 and LS 6-a
const LS_6_TRIM_BALLAST: Option<TrimBallast> = Some(trim_ballast(2.5));

pub(crate) const FAMILY: Family = Family {
    name: "LS 6",
    presets: &[
        Preset {
            id: "ls-6",
            name: "LS 6",
            // TN 6015, page 6-1. The battery in the fin is an option.
            removable_equipment: &[Equipment {
                name: "Fin battery",
                mass: kg(2.6),
                arm: None,
            }],
            trim_ballast: LS_6_TRIM_BALLAST,
            typical_empty_mass: Some(kg(250.)),
            configurations: &[ls_6(LS_6_WATER_TANKS), ls_6_winglets(LS_6_WATER_TANKS)],
            ..SAILPLANE
        },
        Preset {
            id: "ls-6-a",
            name: "LS 6-a",
            trim_ballast: LS_6_TRIM_BALLAST,
            typical_empty_mass: Some(kg(250.)),
            configurations: &[ls_6(LS_6_A_WATER_TANKS), ls_6_winglets(LS_6_A_WATER_TANKS)],
            ..SAILPLANE
        },
        Preset {
            id: "ls-6-b",
            name: "LS 6-b",
            typical_empty_mass: Some(kg(250.)),
            configurations: &[LS_6_B, with_neo_winglets(LS_6_B)],
            ..SAILPLANE
        },
        Preset {
            id: "ls-6-c",
            name: "LS 6-c",
            configurations: &[LS_6_C, with_neo_winglets(LS_6_C), with_17_5m_tips(LS_6_C)],
            ..LS_6_C_LOADING
        },
        Preset {
            id: "ls-6-c18",
            name: "LS 6-c18",
            configurations: &[
                ls_6_18(LS_6_C18_WATER_TANKS),
                with_neo_winglets(ls_6_18(LS_6_C18_WATER_TANKS)),
                with_18m_tips(ls_6_18(LS_6_C18_WATER_TANKS)),
            ],
            ..LS_6_C_LOADING
        },
        Preset {
            id: "ls-6-18w",
            name: "LS 6-18w",
            alternative_names: &["LS 6-c18w"],
            configurations: &[
                ls_6_18(LS_6_18W_WATER_TANKS),
                with_winglets(ls_6_18(LS_6_18W_WATER_TANKS)),
                with_neo_winglets(ls_6_18(LS_6_18W_WATER_TANKS)),
                with_18m_tips(ls_6_18(LS_6_18W_WATER_TANKS)),
            ],
            ..LS_6_C_LOADING
        },
    ],
};
