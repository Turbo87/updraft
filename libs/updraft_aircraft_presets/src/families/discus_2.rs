use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "2a/2b manual": Flight Manual Discus-2a and Discus-2b, October 1998,
//   revision 10, October 2006
// - "2T manual": Flight Manual Discus-2T, June 2001, revision 2, October 2003
// - "2c manual": Flight Manual Discus-2c, January 2005, revision 3, October
//   2006
// - "2cT manual": Flight Manual Discus-2cT, January 2005, revision 2, July 2006
// - "FES manual": Flight Manual Discus-2cFES, January 2016, revision 1, October
//   2017. Technical notes 863-24 and 863-25 change this manual later. These
//   revisions were not available.
// - "2a/2b maintenance manual": Maintenance Manual Discus-2a and Discus-2b,
//   October 1998, page 6.6.2 without a revision
// - "2T maintenance manual": Maintenance Manual Discus-2T, June 2001, revision 6,
//   January 2004, German edition
// - "FES maintenance manual": Maintenance Manual Discus-2cFES, January 2016
// - "EASA.A.049": Type certificate data sheet EASA.A.049, issue 03, March 2017
// - "EASA.A.050": Type certificate data sheet EASA.A.050, issue 05, March 2023
// - "G22CE": FAA type certificate data sheet G22CE for the Discus-2cT, revision 0,
//   January 2009
// - "2T web page": Discus-2T, Schempp-Hirth, archived on 2001-09-13
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-12, which has no page numbers
//
// The flight manuals have the same page numbers with few exceptions. A page
// number without the name of a manual is valid for the flight manuals of all
// variants that use the value.
//
// Some aircraft have other versions of the cited pages, which were not
// available:
//
// - Serial numbers 1 to 12 of the 2a and 2b: water tanks (2a/2b manual, page
//   0.1.2)
// - Serial number 69 of the 2b and serial numbers 1 to 3 of the 2T: V_NE by
//   altitude (2a/2b manual, page 0.1.3, and 2T manual, page 0.1.2)
// - 2b and 2c with the optional rescue system: masses and airspeed markings
//   (2a/2b manual, page 0.1.4, and 2c manual, page 0.1.2)

/// The values that all variants share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2.2, which is page 2.2.1 in the 2T manual and the 2cT manual
        max_winch_launch_speed: Some(kmh(150.)),
        max_aerotow_speed: Some(kmh(180.)),
        max_landing_gear_speed: Some(kmh(180.)),
        flaps: Some(Flaps::None),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The polar curves come from the FES manual, pages 5.3.2.3 (15 m) and 5.3.2.2
/// (18 m). The other manuals have no curve.
///
/// The curve for 15 m is a measurement of a Discus 2a. All variants have the
/// same wing area and aspect ratio at this span (page 1.4.3). The page shows one
/// curve for the winglets of Schempp-Hirth and one for the Maughmer winglets,
/// which differ by less than 0.03 m/s. The polar uses the winglets of
/// Schempp-Hirth.
///
/// The folded propeller of the FES adds about 0.01 m/s to the sink rate (FES
/// manual and 2cT manual, page 5.3.2.1). The curves do not contain this
/// difference.
const POLAR_15M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.62)),
        (kmh(130.), mps(0.98)),
        (kmh(170.), mps(1.97)),
    ],
    kg(348.),
);
const POLAR_18M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.53)),
        (kmh(130.), mps(0.93)),
        (kmh(170.), mps(1.89)),
    ],
    kg(377.),
);

/// Page 5.2.2 of all flight manuals gives the stall speed at two masses.
///
/// The presets always use the higher mass, although the lower mass is closer to
/// the mass of the polar. Most speeds at the lower mass are too low for the
/// speeds at the higher mass, for example 55 km/h at 333 kg and 79 km/h at
/// 525 kg. The manuals say that the airspeed indication oscillates heavily at
/// these speeds.
///
/// For the variants with the four-piece wing, this is also true at the higher
/// mass. This can explain why they have 70 km/h at 525 kg and the other variants
/// have 79 km/h.
const fn stall_speed(speed: f64, mass: f64) -> Option<StallSpeed> {
    Some(StallSpeed {
        speed: kmh(speed),
        mass: Some(kg(mass)),
    })
}

/// The wing of the 2a, 2b, and 2T.
///
/// The winglets are standard from serial number 98 of the 2a and 2b, and an
/// option for the older aircraft (EASA.A.049, pages 21, 22, and 28). They are not
/// a separate configuration, because the DMSt list, the OLC list, and WeGlide do
/// not distinguish them.
const TWO_PIECE_WING: PresetConfiguration = PresetConfiguration {
    id: "default",
    // Page 1.4.3
    wing_area: Some(m2(10.16)),
    // DMSt, page 4
    dmst_index: Some(108.),
    // OLC
    olc_handicap: Some(108.),
    // Page 2.6
    max_takeoff_mass: Some(kg(525.)),
    stall_speed: stall_speed(79., 525.),
    // Page 2.2, which is page 2.2.1 in the 2T manual
    vra: Some(kmh(200.)),
    va: Some(kmh(200.)),
    // Page 4.5.7.1
    vne: Some(Vne {
        speed: kmh(250.),
        constant_up_to: Some(meters(3000.)),
        table: &[
            (meters(4000.), kmh(240.)),
            (meters(5000.), kmh(227.)),
            (meters(6000.), kmh(215.)),
            (meters(7000.), kmh(203.)),
            (meters(8000.), kmh(192.)),
            (meters(9000.), kmh(181.)),
            (meters(10000.), kmh(170.)),
        ],
    }),
    // Page 4.5.3.2
    max_airbrake_speed: Some(kmh(250.)),
    ..base(POLAR_15M)
};

/// The wing of the 2c, 2cT, and FES, which has tips for 15 m and 18 m.
const fn four_piece_wing(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // Page 2.2, which is page 2.2.1 in the 2cT manual
        vra: Some(kmh(190.)),
        va: Some(kmh(190.)),
        // Page 4.5.7.1
        vne: Some(Vne {
            speed: kmh(280.),
            constant_up_to: Some(meters(2000.)),
            table: &[],
        }),
        // Page 4.5.3.2
        max_airbrake_speed: Some(kmh(280.)),
        // Page 2.7
        center_of_gravity_limits: center_of_gravity_limits(280., 420.),
        ..base(polar)
    }
}

const SPAN_15M: PresetConfiguration = PresetConfiguration {
    id: "15m",
    name: Some("15 m"),
    // Page 1.4.3. EASA.A.049, page 31, gives 10.58 m² for the 2c.
    wing_area: Some(m2(10.16)),
    // DMSt, page 4
    dmst_index: Some(108.),
    // OLC
    olc_handicap: Some(108.),
    // Page 2.6
    max_takeoff_mass: Some(kg(525.)),
    stall_speed: stall_speed(70., 525.),
    ..four_piece_wing(POLAR_15M)
};

const SPAN_18M: PresetConfiguration = PresetConfiguration {
    id: "18m",
    name: Some("18 m"),
    // Page 1.4.3
    wing_area: Some(m2(11.39)),
    // DMSt, page 2
    dmst_index: Some(114.),
    // OLC
    olc_handicap: Some(114.),
    // Page 2.6
    max_takeoff_mass: Some(kg(565.)),
    stall_speed: stall_speed(75., 565.),
    ..four_piece_wing(POLAR_18M)
};

const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

/// Page 4.5.6.1 (capacity and dump time) and page 6.2.5 (arm). The FES manual
/// gives the arm for 15 m on page 6.2.6.
const fn wing_tank(dump_time: u64, arm: f64) -> WaterTank {
    WaterTank {
        name: "Wing",
        capacity: liters(2. * 100.),
        dump_time: Some(seconds(dump_time)),
        arm: Some(mm(arm)),
    }
}

/// Page 4.5.6.3 (capacity), page 4.5.6.4 (dump time), and page 6.2.7 (arm). This
/// tank is an option.
const fn tail_tank(capacity: f64, dump_time: u64, arm: f64) -> WaterTank {
    WaterTank {
        name: "Tail",
        capacity: liters(capacity),
        dump_time: Some(seconds(dump_time)),
        arm: Some(mm(arm)),
    }
}

/// The 2c manual gives longer dump times than the manuals of the other variants.
const DISCUS_2C_TANKS: &[WaterTank] = &[wing_tank(390, 207.), tail_tank(8., 96, 4305.)];

/// The 2cT and the FES. The arm of the tail tank is on page 6.2.8 of the FES
/// manual.
const POWERED_2C_TANKS: &[WaterTank] = &[wing_tank(210, 207.), tail_tank(8., 90, 4305.)];

/// Adds the values of the FES.
const fn fes(configuration: PresetConfiguration, weglide_id: u32) -> PresetConfiguration {
    PresetConfiguration {
        weglide_id: Some(weglide_id),
        // Page 2.3
        min_approach_speed: Some(kmh(110.)),
        water_tanks: Some(POWERED_2C_TANKS),
        // FES manual, page 2.2. EASA.A.050, page 34, gives 180 km/h.
        max_aerotow_speed: Some(kmh(170.)),
        ..configuration
    }
}

/// The loading of the variants with the fuselage of the 2b.
///
/// 2a/2b maintenance manual, page 6.6.2, gives the arm of the seat for the 2b. Page
/// 6.6.2 of the 2T maintenance manual and the FES maintenance manual and G22CE, page
/// 3, give the same arm. The maintenance manual of the 2c was not available. Its
/// fuselage has the same width and height as the 2b (page 1.4.3) and the same arm
/// of the trim ballast.
const LOADING: Preset = Preset {
    seats: Some(Seats::One {
        arm: Some(mm(-500.)),
    }),
    trim_ballast: Some(trim_ballast(2.2, -1760.)),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

/// Page 6.2.2. The holder takes three weights.
const fn trim_ballast(piece_mass: f64, arm: f64) -> TrimBallast {
    TrimBallast {
        name: "Nose",
        max_mass: kg(3. * piece_mass),
        piece_mass: Some(kg(piece_mass)),
        arm: Some(mm(arm)),
    }
}

/// The 2T and the 2cT have the same engine and the same fuel capacity.
const TURBO_ENGINE: Option<Engine> = Some(Engine::Sustainer(Drive::Petrol));
const fn turbo_fuel(arm: f64) -> Option<Fuel> {
    Some(Fuel {
        // Page 2.4: total minus unusable fuel
        capacity: Some(liters(13.5 - 0.5)),
        // Page 5.3.2.3, in level flight. It is 8 L/h in a climb.
        consumption_per_hour: Some(liters(9.5)),
        arm: Some(mm(arm)),
    })
}

pub(crate) const FAMILY: Family = Family {
    name: "Discus 2",
    presets: &[
        Preset {
            id: "discus-2a",
            name: "Discus 2a",
            alternative_names: &["Discus 2", "Discus 2ax"],
            // 2a/2b maintenance manual, page 6.6.2
            seats: Some(Seats::One {
                arm: Some(mm(-450.)),
            }),
            trim_ballast: Some(trim_ballast(2.2, -1600.)),
            typical_empty_mass: Some(kg(235.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(451),
                // Page 2.3
                min_approach_speed: Some(kmh(100.)),
                // DMSt, page 4
                dmst_index: Some(109.),
                water_tanks: Some(&[wing_tank(210, 185.), tail_tank(7.8, 90, 4158.)]),
                // Page 2.7
                center_of_gravity_limits: center_of_gravity_limits(247., 381.),
                ..TWO_PIECE_WING
            }],
            ..LOADING
        },
        Preset {
            id: "discus-2b",
            name: "Discus 2b",
            alternative_names: &["Discus 2"],
            typical_empty_mass: Some(kg(235.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(452),
                // Page 2.3
                min_approach_speed: Some(kmh(100.)),
                water_tanks: Some(&[wing_tank(210, 185.), tail_tank(7.8, 90, 4370.)]),
                // Page 2.7
                center_of_gravity_limits: center_of_gravity_limits(250., 396.),
                ..TWO_PIECE_WING
            }],
            ..LOADING
        },
        Preset {
            id: "discus-2t",
            name: "Discus 2T",
            // 2T web page
            typical_empty_mass: Some(kg(290.)),
            engine: TURBO_ENGINE,
            // Arm: 2T maintenance manual, page 6.6.2
            fuel: turbo_fuel(363.),
            configurations: &[PresetConfiguration {
                weglide_id: Some(450),
                // Page 2.3
                min_approach_speed: Some(kmh(105.)),
                water_tanks: Some(&[wing_tank(210, 185.), tail_tank(7.8, 90, 4370.)]),
                // Page 2.7. The forward limit is 250 mm without the engine.
                center_of_gravity_limits: center_of_gravity_limits(270., 396.),
                ..TWO_PIECE_WING
            }],
            ..LOADING
        },
        Preset {
            id: "discus-2c",
            name: "Discus 2c",
            typical_empty_mass: Some(kg(278.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(454),
                    // Page 2.3
                    min_approach_speed: Some(kmh(105.)),
                    water_tanks: Some(DISCUS_2C_TANKS),
                    ..SPAN_15M
                },
                PresetConfiguration {
                    weglide_id: Some(108),
                    // Page 2.3
                    min_approach_speed: Some(kmh(105.)),
                    water_tanks: Some(DISCUS_2C_TANKS),
                    ..SPAN_18M
                },
            ],
            ..LOADING
        },
        Preset {
            id: "discus-2ct",
            name: "Discus 2cT",
            // 2cT manual, page 1.4.3, with the engine
            typical_empty_mass: Some(kg(330.)),
            engine: TURBO_ENGINE,
            // Arm: G22CE, page 3
            fuel: turbo_fuel(365.),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(456),
                    // Page 2.3
                    min_approach_speed: Some(kmh(110.)),
                    water_tanks: Some(POWERED_2C_TANKS),
                    ..SPAN_15M
                },
                PresetConfiguration {
                    weglide_id: Some(110),
                    // Page 2.3
                    min_approach_speed: Some(kmh(110.)),
                    water_tanks: Some(POWERED_2C_TANKS),
                    ..SPAN_18M
                },
            ],
            ..LOADING
        },
        Preset {
            id: "discus-2c-fes",
            name: "Discus 2c FES",
            // FES maintenance manual, page 6.7. The aircraft can fly as a glider
            // without these items. Technical note 863-25 and newer aircraft have
            // improved batteries, and their mass was not available.
            propulsion_equipment: &[
                Equipment {
                    name: "FES batteries",
                    mass: kg(33.),
                    arm: Some(mm(981.)),
                },
                Equipment {
                    name: "Propeller blades",
                    mass: kg(0.7),
                    arm: Some(mm(-1866.)),
                },
            ],
            trim_ballast: Some(trim_ballast(3.5, -1085.)),
            // EASA.A.050, page 32
            engine: Some(Engine::Sustainer(Drive::Electric)),
            typical_empty_mass: Some(kg(345.)),
            configurations: &[fes(SPAN_15M, 455), fes(SPAN_18M, 109)],
            ..LOADING
        },
    ],
};
