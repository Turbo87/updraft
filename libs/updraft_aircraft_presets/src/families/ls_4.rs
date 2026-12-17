use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, Flaps, Polar,
    Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "LS 4 manual": Flight Manual LS 4, January 1981, with the pages of technical
//   note 4049, February 2019
// - "LS 4-a manual": Flight Manual LS 4-a, January 1984, revision 6, February
//   2019. Only the pages 1-1, 1-2, 2-3, and 9-8 to 9-12 were available.
// - "LS 4-a US manual": Flight Manual LS 4-a, US edition, November 1983,
//   revision 1, March 1999. The list of pages in the LS 4-a manual gives the
//   same date for each page that the presets use, except page 2-4.
// - "LS 4-b manual": Flight Manual LS 4-b (without fin tank), March 1992,
//   revision 5, February 2019
// - "LS 4-b tail tank manual": Flughandbuch LS 4-b (mit Seitenflossentank),
//   January 1995, revision SF3, May 2011
// - "Maintenance manual": Maintenance Manual LS 4, LS 4-a, LS 4-b, May 2011,
//   amendment 1, February 2019
// - "EASA.A.095": Type certificate data sheet EASA.A.095, issue 13, March 2026
// - "G45EU": FAA type certificate data sheet G45EU for the LS 4 and the LS 4-a,
//   revision 4, February 2023
// - "EASA STC 10080554": Supplemental type certificate for the LS 4 Jet,
//   November 2022
// - "German LS 4 manual": Flughandbuch LS 4, May 2011
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-12, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The DMSt list, the OLC list, and WeGlide do not distinguish the LS 4, -a, and
// -b.

/// The values that all variants share.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    name: Some("Standard tips"),
    // EASA.A.095, pages 49, 53, and 57
    wing_area: Some(m2(10.5)),
    // DMSt, page 4
    dmst_index: Some(104.),
    flaps: Some(Flaps::None),
    // LS 4-a US manual, page 5-1, and LS 4-b tail tank manual, page 5-4, for the
    // wing loading of 33 kg/m². The LS 4-b manual, page 5-2, shows the same curve
    // for 35 kg/m². The LS 4 manual has no polar. The LS 4 has the same span and
    // the same wing area.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.64)),
            (kmh(130.), mps(1.07)),
            (kmh(170.), mps(2.1)),
        ],
        kg(33. * 10.5),
    ))
};

/// The values that the LS 4, -a, and -b share.
const GLIDER: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(483),
    // OLC
    olc_handicap: Some(104.),
    // LS 4 manual, page 1-4, LS 4-a US manual, page 2-2, and LS 4-b manual,
    // page 2-3
    min_approach_speed: Some(kmh(90.)),
    // LS 4 manual, page 1-6, EASA.A.095, page 53, and LS 4-b manual, page 2-5.
    //
    // - The aft limit of the LS 4 is 375 mm without technical note LS-S-01
    //   (EASA.A.095, page 49).
    // - The LS 4-a US manual, page 2-4, gives an aft limit of 330 mm with 170 kg
    //   of water.
    // - The diagram of the LS 4-b is narrower above 407 kg and below 365 kg. At
    //   525 kg, its aft limit is 361 mm, or 392 mm with the tail tank (LS 4-b tail
    //   tank manual, page 2-8).
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(225.),
        aft: mm(400.),
    })),
    ..BASE
};

const LS_4: PresetConfiguration = PresetConfiguration {
    // LS 4 manual, page 1-5
    max_takeoff_mass: Some(kg(472.)),
    // LS 4 manual, page 1-5 (capacity) and page 3-8 (10 L in about 10 s)
    water_tanks: Some(&[wing(140., 140)]),
    // LS 4 manual, page 3-11. This is the upper end of the range from 65 to
    // 70 km/h without water.
    stall_speed: Some(StallSpeed {
        speed: kmh(70.),
        mass: None,
    }),
    // LS 4 manual, page 1-2
    vra: Some(kmh(180.)),
    va: Some(kmh(180.)),
    max_winch_launch_speed: Some(kmh(130.)),
    max_aerotow_speed: Some(kmh(180.)),
    // LS 4 manual, page 1-2 (speed) and page 3-13 (altitude)
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: Some(meters(2000.)),
        table: &[],
    }),
    // EASA.A.095, page 49
    max_landing_gear_speed: Some(kmh(270.)),
    // LS 4 manual, page 2-2
    max_airbrake_speed: Some(kmh(270.)),
    ..GLIDER
};

/// The limits that the LS 4-a and the LS 4-b share.
const LS_4_A_AND_B: PresetConfiguration = PresetConfiguration {
    // LS 4-a manual, page 2-3, and LS 4-b manual, page 2-4
    max_takeoff_mass: Some(kg(525.)),
    // LS 4-a US manual, page 2-1, and LS 4-b manual, page 2-2
    vra: Some(kmh(190.)),
    va: Some(kmh(190.)),
    max_winch_launch_speed: Some(kmh(140.)),
    max_aerotow_speed: Some(kmh(190.)),
    max_landing_gear_speed: Some(kmh(280.)),
    max_airbrake_speed: Some(kmh(280.)),
    // The same pages (speed). LS 4-a US manual, page 4-11, and LS 4-b manual,
    // page 2-2 (altitude).
    vne: Some(Vne {
        speed: kmh(280.),
        constant_up_to: Some(meters(2000.)),
        table: &[],
    }),
    ..GLIDER
};

const LS_4_A: PresetConfiguration = PresetConfiguration {
    // LS 4-a manual, page 2-3 (capacity), and LS 4-a US manual, page 4-7 (10 L in
    // about 10 s)
    water_tanks: Some(&[wing(170., 170)]),
    // LS 4-a US manual, page 4-9, for the wing loading of 33 kg/m². This is the
    // upper end of the range from 65 to 70 km/h.
    stall_speed: Some(StallSpeed {
        speed: kmh(70.),
        mass: Some(kg(33. * 10.5)),
    }),
    ..LS_4_A_AND_B
};

const LS_4_B: PresetConfiguration = PresetConfiguration {
    // LS 4-b manual, page 2-4 (capacity) and page 4-7 (10 L in about 15 s). The
    // smaller tanks of 100 L are an option.
    water_tanks: Some(&[wing(160., 240), tail(240)]),
    // LS 4-b manual, page 5-2
    stall_speed: Some(StallSpeed {
        speed: kmh(68.),
        mass: Some(kg(350.)),
    }),
    ..LS_4_A_AND_B
};

/// The arm comes from G45EU, page 2, which gives the same value for the water bags
/// with 2 × 70 L and 2 × 85 L.
///
/// The sheet does not contain the LS 4-b, but this variant can have the same bags
/// with 2 × 70 L (maintenance manual, pages 1-6 and 1-7). The preset assumes the same
/// arm for its other bags, because the arm in the sheet does not depend on the size.
const fn wing(capacity: f64, dump_time: u64) -> WaterTank {
    WaterTank {
        name: "Wing",
        capacity: liters(capacity),
        dump_time: Some(seconds(dump_time)),
        arm: Some(mm(180.)),
    }
}

/// The water bags for the neo winglets. They are 0.75 m farther outboard than the
/// standard bags (technical note 4047, March 2003), and no source gives their arm.
const fn neo_wing(capacity: f64, dump_time: u64) -> WaterTank {
    WaterTank {
        arm: None,
        ..wing(capacity, dump_time)
    }
}

/// The optional tail tank of the LS 4-b. LS 4-b tail tank manual, page 2-7.
///
/// The capacity is 3.5 L with a battery box. The manual gives no dump time, but
/// the tail tank empties faster than the wing tanks (page 4-14). The time of the
/// wing tanks is therefore the upper limit.
const fn tail(wing_dump_time: u64) -> WaterTank {
    WaterTank {
        name: "Tail",
        capacity: liters(5.),
        dump_time: Some(seconds(wing_dump_time)),
        arm: None,
    }
}

/// Adds the winglets of technical note 4045 to a configuration with standard
/// tips.
///
/// They decrease the maximum mass by 10 kg and limit the water to 100 kg (LS 4
/// manual, page 1-5, LS 4-a manual, page 2-3, and LS 4-b manual, page 2-4). With
/// the tail tank, the two tanks of the LS 4-b hold 5 kg more than this limit. The
/// manuals give no other speed limits, stall speed, or polar for the winglets, so
/// these values are the ones of the standard tips.
const fn winglets(
    configuration: PresetConfiguration,
    max_takeoff_mass: f64,
    water_tanks: &'static [WaterTank],
) -> PresetConfiguration {
    PresetConfiguration {
        id: "winglets",
        name: Some("Winglets"),
        weglide_id: Some(478),
        // DMSt, page 4
        dmst_index: Some(105.),
        // OLC
        olc_handicap: Some(104.),
        max_takeoff_mass: Some(kg(max_takeoff_mass)),
        water_tanks: Some(water_tanks),
        ..configuration
    }
}

/// Adds the neo winglets of technical note 4049 to a configuration with standard
/// tips.
///
/// LS 4-a manual, page 9-9, gives the maximum mass of the LS 4 and the LS 4-a, and
/// LS 4-b manual, page 9-3, the one of the LS 4-b. The same pages and LS 4 manual,
/// page 4-2, give the water. Other water bags with 100 L are an option.
///
/// The manuals give no other speed limits or stall speed. They say only that the
/// best glide ratio increases by 2 points (LS 4-a manual, page 9-12, and LS 4-b
/// manual, page 9-6). The polar is therefore the one of the standard tips.
const fn neo(
    configuration: PresetConfiguration,
    max_takeoff_mass: f64,
    water_tanks: &'static [WaterTank],
) -> PresetConfiguration {
    PresetConfiguration {
        id: "neo",
        name: Some("Neo winglets"),
        weglide_id: Some(479),
        // DMSt, page 4
        dmst_index: Some(106.),
        // OLC
        olc_handicap: Some(105.),
        max_takeoff_mass: Some(kg(max_takeoff_mass)),
        water_tanks: Some(water_tanks),
        ..configuration
    }
}

/// The arm of the pilot. LS 4-a US manual, page 6-6.
///
/// The arm depends on the mass and the size of the pilot. This value is valid
/// for 85 kg and the aft limit. The arm for the forward limit is -587 mm. G45EU,
/// pages 1 and 2, gives -615 mm without a pilot mass. The manuals of the LS 4 and
/// the LS 4-b give no arm, but all variants have the same loading table
/// (maintenance manual, page 2-6).
const SEATS: Option<Seats> = Some(Seats::One {
    arm: Some(mm(-527.)),
});

/// The loading of the LS 4, -a, and -b.
///
/// The arms of the baggage and the trim ballast come from G45EU, pages 1 and 2.
/// The sheet does not contain the LS 4-b, but its fuselage has the same length
/// (EASA.A.095, pages 49, 53, and 57). In all variants, one trim weight in front of
/// the rudder pedals replaces 5 kg of pilot mass (LS 4 manual, page 1-5, and LS 4-b
/// manual, page 4-6).
const LOADING: Preset = Preset {
    seats: SEATS,
    baggage_arm: Some(mm(200.)),
    // Maintenance manual, page 2-1, for all variants. The older LS 4-a US manual,
    // page 9-3, gives 2.7 kg.
    removable_equipment: &[Equipment {
        name: "Fin battery",
        mass: kg(2.6),
        arm: None,
    }],
    // LS 4 manual, page 1-5 (number) and page 1-10 (mass), LS 4-a manual,
    // page 2-3 (number), LS 4-a US manual, page 9-3 (mass), and LS 4-b manual,
    // page 4-6
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(3. * 2.45),
        piece_mass: Some(kg(2.45)),
        arm: Some(mm(-1715.)),
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "LS 4",
    presets: &[
        Preset {
            id: "ls-4",
            name: "LS 4",
            // German LS 4 manual, page 1-5
            typical_empty_mass: Some(kg(235.)),
            configurations: &[
                LS_4,
                winglets(LS_4, 462., &[wing(100., 100)]),
                neo(LS_4, 472., &[neo_wing(112., 112)]),
            ],
            ..LOADING
        },
        Preset {
            id: "ls-4-a",
            name: "LS 4-a",
            // LS 4-a US manual, page 9-2. The value is only an example for the water ballast
            // table.
            typical_empty_mass: Some(kg(260.)),
            configurations: &[
                LS_4_A,
                winglets(LS_4_A, 515., &[wing(100., 100)]),
                neo(LS_4_A, 505., &[neo_wing(112., 112)]),
            ],
            ..LOADING
        },
        Preset {
            id: "ls-4-b",
            name: "LS 4-b",
            // Maintenance manual, page 2-5. The value is only an example for the calculation of
            // the loading limits.
            typical_empty_mass: Some(kg(255.)),
            configurations: &[
                LS_4_B,
                winglets(LS_4_B, 515., &[wing(100., 150), tail(150)]),
                neo(LS_4_B, 505., &[neo_wing(112., 168), tail(168)]),
            ],
            ..LOADING
        },
        // A conversion of the LS 4, -a, or -b (EASA STC 10080554). The flight
        // manual supplement was not available. The masses, speeds, and center of
        // gravity limits are empty, because they depend on the converted variant.
        // The OLC list does not contain the LS 4 Jet.
        Preset {
            id: "ls-4-jet",
            name: "LS 4 Jet",
            seats: SEATS,
            engine: Some(Engine::Sustainer(Drive::Jet)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(625),
                    ..BASE
                },
                // The polar is the one of the standard tips.
                PresetConfiguration {
                    id: "neo",
                    name: Some("Neo winglets"),
                    weglide_id: Some(615),
                    // DMSt, page 4
                    dmst_index: Some(106.),
                    ..BASE
                },
            ],
            ..Preset::EMPTY
        },
    ],
};
