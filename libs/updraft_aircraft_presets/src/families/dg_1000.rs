use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "S manual": Flight Manual DG-1000S, March 2002, revision 21, June 2023
// - "T manual": Flight Manual DG-1000T, July 2005, revision 8, May 2010, with
//   the changed pages of the later technical notes up to TN 1000/52, August 2025
// - "M manual": Flight Manual DG-1001M, October 2010, revision 3, July 2015,
//   with the changed pages of the later technical notes up to TN 1000/47
// - "E manual": Flight Manual DG-1001E, December 2022, revision 1, October 2023,
//   German edition
// - "S maintenance manual": Maintenance Manual DG-1000S, March 2002, revision
//   23, December 2023
// - "T maintenance manual": Maintenance Manual DG-1000T, June 2005, with pages
//   up to May 2008
// - "E maintenance manual": Maintenance Manual DG-1001E, December 2022, revision
//   1, October 2023
// - "EASA.A.072": Type certificate data sheet EASA.A.072, issue 14, November
//   2025
// - "LBA 413": Type certificate data sheet LBA 413, issue 01, March 2002
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// Technical note DG-G-17 of August 2025 gives each flight manual a newer
// revision. It changes only the cover pages and the lists of revisions.
//
// A page number without the name of a manual is valid for the flight manuals of
// all variants that use the value.

/// The values that all variants share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2.3. The M manual and the E manual have the table for
        // V<sub>NE</sub> on page 2.4. The calculation repeats this table up to its
        // end at 8000 m.
        vne: Some(Vne {
            speed: kmh(270.),
            constant_up_to: Some(meters(3000.)),
            table: &[],
        }),
        vra: Some(kmh(185.)),
        va: Some(kmh(185.)),
        max_winch_launch_speed: Some(kmh(150.)),
        max_aerotow_speed: Some(kmh(185.)),
        max_landing_gear_speed: Some(kmh(185.)),
        // S manual, page 2.7, and page 2.9 of the other manuals. The table of the
        // load factors permits extended airbrakes at V<sub>NE</sub>.
        max_airbrake_speed: Some(kmh(270.)),
        flaps: Some(Flaps::None),
        water_tanks: Some(&[WING_TANK, TAIL_TANK]),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// - Capacity: page 6.5
/// - Dump time: the capacity divided by the rate of 0.5 L/s from the S manual,
///   page 4.15, the T manual, page 4.18, the M manual, page 4.27, and the E
///   manual, page 4.21. The manuals do not say if this is the rate of one tank or
///   of both tanks. The preset uses the longer time.
/// - Arm: S manual and T manual, page 6.11, M manual, page 6.15, and E manual,
///   page 6.13
const WING_TANK: WaterTank = WaterTank {
    name: "Wing",
    capacity: liters(2. * 80.),
    dump_time: Some(seconds(160 * 2)),
    arm: Some(mm(206.)),
};

/// - Capacity: page 6.5
/// - Dump time: the upper limit from the S maintenance manual, the T maintenance
///   manual, and the E maintenance manual, page 1.14
/// - Arm: S manual and T manual, page 6.11, and E manual, page 6.13
///
/// All water tanks are an option for 18 m (page 1.4, and page 1.5 of the E
/// manual).
const TAIL_TANK: WaterTank = WaterTank {
    name: "Tail",
    capacity: liters(6.2),
    dump_time: Some(seconds(120)),
    arm: Some(mm(5260.)),
};

/// The polar curves for the low and the middle wing loading. The S manual, the T
/// manual, and the E manual have the same curves on page 5.6 (20 m) and page 5.7
/// (18 m). The M manual has the curves for 20 m on page 5.9.
///
/// Each variant uses the curve that is closest to its wing loading with one pilot
/// (page 1.5, calculated from the empty mass for the DG-1001E). This is the low
/// curve for the DG-1000S and the DG-1000T, and the middle curve for the heavier
/// DG-1001M and DG-1001E.
const POLAR_20M_LOW: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.55)),
        (kmh(130.), mps(1.03)),
        (kmh(170.), mps(2.47)),
    ],
    kg(28. * 17.53),
);
const POLAR_20M_MIDDLE: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.57)),
        (kmh(130.), mps(0.88)),
        (kmh(170.), mps(1.87)),
    ],
    kg(35. * 17.53),
);
const POLAR_18M_LOW: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.62)),
        (kmh(130.), mps(1.05)),
        (kmh(170.), mps(2.4)),
    ],
    kg(30. * 16.72),
);
const POLAR_18M_MIDDLE: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.65)),
        (kmh(130.), mps(0.94)),
        (kmh(170.), mps(1.89)),
    ],
    kg(36. * 16.72),
);

// The aircraft can also have end plates instead of wing tips, for a span of
// 17.2 m. They have no configuration, because the manuals give no polar for them.

// The wing areas of all spans come from page 1.5. The maximum masses come from
// the S manual, page 2.5, and page 2.7 of the other manuals.

const fn span_18m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "18m",
        name: Some("18 m"),
        wing_area: Some(m2(16.72)),
        max_takeoff_mass: Some(kg(750.)),
        // DMSt, page 8
        dmst_index: Some(106.),
        // OLC
        olc_handicap: Some(106.),
        ..base(polar)
    }
}

/// The 18 m tips with winglets. The manuals have no own polar curve for them, so
/// the polar is the one without winglets. The best glide ratio is 0.5 points
/// higher with winglets (S manual, page 5.5).
const fn span_18m_neo(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "18m-neo",
        name: Some("18 m neo"),
        // DMSt, page 8
        dmst_index: Some(107.),
        olc_handicap: None,
        ..span_18m(polar)
    }
}

/// The tips up to serial number 10-275. They also have winglets.
const fn span_20m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "20m",
        name: Some("20 m"),
        wing_area: Some(m2(17.53)),
        // The DG-1000S and the DG-1000T had a limit of 750 kg before technical note
        // 1000/45. The note applies to all of them, with a deadline in September 2022.
        max_takeoff_mass: Some(kg(790.)),
        // DMSt, page 8
        dmst_index: Some(111.),
        // OLC
        olc_handicap: Some(110.),
        ..base(polar)
    }
}

/// The tips from serial number 10-276, which also fit the older aircraft (S
/// manual, page 1.4). The manuals give the same limits, stall speeds, and polar
/// for both tips.
const fn span_20m_neo(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "20m-neo",
        name: Some("20 m neo"),
        // DMSt, page 8
        dmst_index: Some(112.),
        olc_handicap: None,
        ..span_20m(polar)
    }
}

const fn center_of_gravity_limits(forward: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(440.),
    }))
}

const fn stall_speed(speed: f64, mass: f64) -> Option<StallSpeed> {
    Some(StallSpeed {
        speed: kmh(speed),
        mass: Some(kg(mass)),
    })
}

/// The limits of the DG-1000S. The stall speeds at 500 kg come from page 5.4. The
/// DG-1000T has the same stall speeds and the same approach speed on the same
/// pages of its manual.
const fn glider(
    configuration: PresetConfiguration,
    stall_speed_at_500kg: f64,
) -> PresetConfiguration {
    PresetConfiguration {
        stall_speed: stall_speed(stall_speed_at_500kg, 500.),
        // Page 2.4
        min_approach_speed: Some(kmh(100.)),
        // S manual, page 2.6
        center_of_gravity_limits: center_of_gravity_limits(190.),
        ..configuration
    }
}

const GLIDER_18M: PresetConfiguration = glider(span_18m(POLAR_18M_LOW), 66.4);
const GLIDER_18M_NEO: PresetConfiguration = glider(span_18m_neo(POLAR_18M_LOW), 64.1);
const GLIDER_20M: PresetConfiguration = glider(span_20m(POLAR_20M_LOW), 64.9);
const GLIDER_20M_NEO: PresetConfiguration = glider(span_20m_neo(POLAR_20M_LOW), 64.9);

const fn turbo(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        // T manual, page 2.8
        center_of_gravity_limits: center_of_gravity_limits(200.),
        ..configuration
    }
}

/// The limits of the DG-1001M. Its manual and EASA.A.072, page 16, permit only
/// the span of 20 m.
const fn self_launcher(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        // Page 5.5
        stall_speed: stall_speed(69.7, 600.),
        // Page 2.4
        min_approach_speed: Some(kmh(105.)),
        // Page 2.8, with the engine. The forward limit is 200 mm without it.
        center_of_gravity_limits: center_of_gravity_limits(320.),
        // The wing tanks are an option (page 1.4). There is no tail tank: the
        // manual says that its section 6.8.6 is not effective.
        water_tanks: Some(&[WING_TANK]),
        ..configuration
    }
}

/// The limits of the DG-1001E. The stall speeds at 600 kg come from page 5.4. The
/// polar curves are valid without the propeller blades. The blades reduce the
/// glide ratio by approximately one point (page 5.5).
const fn electric(
    configuration: PresetConfiguration,
    stall_speed_at_600kg: f64,
) -> PresetConfiguration {
    PresetConfiguration {
        stall_speed: stall_speed(stall_speed_at_600kg, 600.),
        // E manual, page 2.5
        min_approach_speed: Some(kmh(110.)),
        // E manual, page 2.8
        center_of_gravity_limits: center_of_gravity_limits(190.),
        ..configuration
    }
}

/// The loading of all variants. The arms come from the S manual and the T manual,
/// page 6.11, the M manual, page 6.15, and the E manual, page 6.13.
const LOADING: Preset = Preset {
    // The values for a pilot of 85 kg and the aft limit of the center of gravity.
    // The arms are from -1395 to -1335 mm (front) and from -323 to -272 mm (rear)
    // for 85 to 110 kg and both limits. Lighter pilots sit up to 7 mm further
    // forward.
    seats: Some(Seats::Tandem {
        front_arm: Some(mm(-1341.)),
        rear_arm: Some(mm(-277.)),
    }),
    baggage_arm: Some(mm(270.)),
    // S manual, T manual, and E manual, page 6.6, and M manual, page 6.5. The box
    // in the fin takes four weights of 2.4 kg and two of 1.2 kg.
    //
    // Two optional boxes in the front cockpit take four weights of at least 2.4 kg
    // (S manual, page 7.11, T manual, page 7.23, M manual, page 7.29, and E manual,
    // page 7.27), with an arm of -1960 mm.
    trim_ballast: Some(TrimBallast {
        name: "Fin",
        max_mass: kg(12.),
        piece_mass: Some(kg(1.2)),
        arm: Some(mm(5400.)),
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

/// The battery is an option for the variants with an engine (page 6.5, and TN
/// 1000/18 for the T manual). The empty mass of the DG-1000T and the DG-1001M does
/// not include it.
///
/// The DG-1000S needs this battery or a weight of the same mass, and its empty
/// mass includes it (S manual, pages 6.5 and 6.7).
const FIN_BATTERY: Equipment = Equipment {
    name: "Fin battery",
    mass: kg(5.5),
    arm: Some(mm(5340.)),
};

pub(crate) const FAMILY: Family = Family {
    name: "DG-1000",
    presets: &[
        Preset {
            id: "dg-1000",
            name: "DG-1000S",
            alternative_names: &["DG-1000", "DG-1001", "DG-1001S"],
            typical_empty_mass: Some(kg(415.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(355),
                    ..GLIDER_18M
                },
                PresetConfiguration {
                    weglide_id: Some(607),
                    ..GLIDER_18M_NEO
                },
                PresetConfiguration {
                    weglide_id: Some(346),
                    ..GLIDER_20M
                },
                PresetConfiguration {
                    weglide_id: Some(585),
                    ..GLIDER_20M_NEO
                },
            ],
            ..LOADING
        },
        // The DG-1000S with a fixed landing gear. The S manual and EASA.A.072, page
        // 5, cover both landing gears and give the same values for them. Aircraft
        // with the first version of the fixed landing gear have a maximum mass of
        // 630 kg (LBA 413, page 2). The current version with a disc brake does not
        // have this limit (EASA.A.072, page 27).
        Preset {
            id: "dg-1001-club",
            name: "DG-1001 Club",
            typical_empty_mass: Some(kg(415.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(360),
                    max_landing_gear_speed: None,
                    // DMSt, page 8
                    dmst_index: Some(104.),
                    // OLC. The entry is "DG 1001/18m FG WL". It is the only one for
                    // a fixed landing gear without the word "neo".
                    olc_handicap: Some(104.),
                    ..GLIDER_18M
                },
                PresetConfiguration {
                    weglide_id: Some(609),
                    max_landing_gear_speed: None,
                    // DMSt, page 8
                    dmst_index: Some(105.),
                    // OLC
                    olc_handicap: Some(107.),
                    ..GLIDER_18M_NEO
                },
                PresetConfiguration {
                    max_landing_gear_speed: None,
                    // The DMSt list has the fixed landing gear only with 18 m.
                    dmst_index: None,
                    // OLC
                    olc_handicap: Some(111.),
                    ..GLIDER_20M_NEO
                },
            ],
            ..LOADING
        },
        Preset {
            id: "dg-1000t",
            name: "DG-1000T",
            alternative_names: &["DG-1001T"],
            // T manual, page 1.5
            typical_empty_mass: Some(kg(465.)),
            removable_equipment: &[FIN_BATTERY],
            // T manual, page 1.4
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // T manual, page 2.6: total minus unusable fuel
                capacity: Some(liters(22. - 0.5)),
                // T manual, page 5.9, in level flight: 127 km/h and 10.4 km/L
                consumption_per_hour: Some(liters(127. / 10.4)),
                // T manual, page 6.11
                arm: Some(mm(573.)),
            }),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(356),
                    ..turbo(GLIDER_18M)
                },
                PresetConfiguration {
                    weglide_id: Some(608),
                    ..turbo(GLIDER_18M_NEO)
                },
                PresetConfiguration {
                    weglide_id: Some(347),
                    ..turbo(GLIDER_20M)
                },
                PresetConfiguration {
                    weglide_id: Some(586),
                    ..turbo(GLIDER_20M_NEO)
                },
            ],
            ..LOADING
        },
        Preset {
            id: "dg-1001m",
            name: "DG-1001M",
            alternative_names: &["DG-1000M"],
            removable_equipment: &[FIN_BATTERY],
            // M manual, page 1.4
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // M manual, page 2.6: total minus unusable fuel
                capacity: Some(liters(41. - 1.)),
                // M manual, page 5.12, in level flight: 150 km/h and 6.8 km/L
                consumption_per_hour: Some(liters(150. / 6.8)),
                // M manual, page 6.15. The example on page 6.14 uses 369 mm for
                // 20 kg of fuel.
                arm: Some(mm(425.)),
            }),
            typical_empty_mass: Some(kg(520.)),
            configurations: &[
                PresetConfiguration {
                    id: "default",
                    weglide_id: Some(345),
                    ..self_launcher(span_20m(POLAR_20M_MIDDLE))
                },
                PresetConfiguration {
                    weglide_id: Some(584),
                    ..self_launcher(span_20m_neo(POLAR_20M_MIDDLE))
                },
            ],
            ..LOADING
        },
        // The E manual has the 20 m tips only with neo winglets (page 1.4).
        Preset {
            id: "dg-1001e",
            name: "DG-1001E",
            alternative_names: &["DG-1001 FES"],
            // E manual, page 1.5, without the FES batteries
            typical_empty_mass: Some(kg(462.)),
            // The aircraft can fly without the FES batteries. It then needs the
            // battery in the fin (page 2.13).
            //
            // The weighing report has two empty masses (page 6.8). The one for 20 m
            // includes the FES batteries. The one for 18 m includes the battery in
            // the fin. The preset shows both items, so the empty mass
            // must be without them.
            //
            // Aircraft without technical note 1000/48 can have other FES
            // batteries. Their mass was not available.
            propulsion_equipment: &[
                // E manual, page 2.6 (mass of one battery) and page 6.13 (arm)
                Equipment {
                    name: "FES batteries",
                    mass: kg(2. * 28.6),
                    arm: Some(mm(1309.)),
                },
            ],
            removable_equipment: &[FIN_BATTERY],
            // E manual, page 1.5
            engine: Some(Engine::Sustainer(Drive::Electric)),
            configurations: &[
                PresetConfiguration {
                    // The DMSt list and the OLC list have the DG-1001E only with
                    // neo winglets.
                    dmst_index: None,
                    olc_handicap: None,
                    // The E manual has no stall speed for these tips. This is the
                    // value of the T manual for the same wing. The stall speeds
                    // with winglets are the same in both manuals.
                    ..electric(span_18m(POLAR_18M_MIDDLE), 72.8)
                },
                PresetConfiguration {
                    weglide_id: Some(551),
                    // OLC
                    olc_handicap: Some(107.),
                    ..electric(span_18m_neo(POLAR_18M_MIDDLE), 70.2)
                },
                PresetConfiguration {
                    weglide_id: Some(550),
                    // OLC
                    olc_handicap: Some(111.),
                    ..electric(span_20m_neo(POLAR_20M_MIDDLE), 71.1)
                },
            ],
            ..LOADING
        },
    ],
};
