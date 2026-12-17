use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "3D manual": Flight Manual Nimbus-3D, November 1988, with revisions up to number
//   7, March 1994. The pages of revision 3 for the optional tips and some pages of
//   revision 6 were not available.
// - "LBA 373", "LBA 847 DT", and "LBA 847 DM": Type certificate data sheets LBA 373,
//   Nimbus-3D, issue 3, December 1992, and LBA 847, part Nimbus-3DT, issue 4, October
//   1992, and part Nimbus-3DM, issue 1, April 1991. The page numbers include the title
//   page.
// - "BGA sheet": BGA glider data sheet Nimbus 3DT, November 2002. The British Gliding
//   Association (BGA) made it from the manual of November 1987. The presets use it
//   only for the arms of the seats, and for the fuel and the fin tank of the 3DT,
//   because no other available source gives these values.
// - "Company page": Page about the Nimbus-3DM in the company history on the website of
//   Schempp-Hirth, archived on 2002-04-27
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-14, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// No manual of the 3DT and the 3DM was available. Their limits come from the
// certificates. The other values come from the 3D manual, for the parts that are the
// same. One repair manual covers the structure of all three variants (LBA 373, page 4,
// LBA 847 DT, page 5, and LBA 847 DM, page 4).
//
// The DMSt list and WeGlide also contain the 3DM with 25.6 m. It has no configuration.
// The certificate gives only 24.6 m (LBA 847 DM, page 3).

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

/// The switch speeds come from the 3D manual, page 4.5.3.3, which has one table for
/// 650 kg and one for 750 kg. The variants with an engine use the speeds for 750 kg,
/// because their empty mass is higher. The manual gives the range of +1 also for +2,
/// but recommends +2 only for narrow thermals. It has no range for L.
const fn flaps(reference_mass: f64, settings: &'static [FlapSetting]) -> Option<Flaps> {
    Some(Flaps::Settings {
        reference_mass: Some(kg(reference_mass)),
        settings,
    })
}

const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

/// The tanks in the outer wings. 3D manual, page 4.5.6.1 (capacity and dump time) and
/// page 6.2.5 (arm). The dump time is an approximate value.
///
/// Page 6.2.5 limits the water of the 3D to 110 kg, also with a light crew. The
/// preset has the capacity of the tanks, because the dump time is for full tanks.
const WING_TANK: WaterTank = WaterTank {
    name: "Wing",
    capacity: liters(2. * 84.),
    dump_time: Some(seconds(330)),
    arm: Some(mm(24.)),
};

/// The fin tank, which is an option. It opens when the pilot fully extends the
/// airbrakes. 3D manual, page 4.5.6.2B (dump time) and page 6.2.8 (arm).
const fn fin_tank(capacity: f64, dump_time: Option<u64>) -> WaterTank {
    WaterTank {
        name: "Tail",
        capacity: liters(capacity),
        dump_time: match dump_time {
            Some(dump_time) => Some(seconds(dump_time)),
            None => None,
        },
        arm: Some(mm(5290.)),
    }
}

/// The values that all variants share.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "24-6m",
    name: Some("24.6 m"),
    // 3D manual, page 1.4.2
    wing_area: Some(m2(16.85)),
    // DMSt, page 1
    dmst_index: Some(120.),
    // OLC
    olc_handicap: Some(120.),
    // 3D manual, page 5.2.2, for flap +2 with retracted airbrakes. The manual gives the
    // speed for flap L only with extended airbrakes. It is 80 km/h. The manual also
    // gives 69 km/h at 635 kg.
    stall_speed: Some(StallSpeed {
        speed: kmh(79.),
        mass: Some(kg(750.)),
    }),
    // 3D manual, page 2.2, LBA 847 DT, page 4, and LBA 847 DM, page 3
    vra: Some(kmh(190.)),
    va: Some(kmh(190.)),
    max_aerotow_speed: Some(kmh(180.)),
    max_landing_gear_speed: Some(kmh(180.)),
    // 3D manual, page 4.5.7.1. The certificate of the 3DT and the 3DM gives the same
    // V<sub>NE</sub>, but no limits for higher altitudes. The BGA sheet gives the same
    // limits for the 3DT.
    vne: Some(Vne {
        speed: kmh(275.),
        constant_up_to: Some(meters(2000.)),
        table: &[
            (meters(3000.), kmh(263.)),
            (meters(4000.), kmh(249.)),
            (meters(5000.), kmh(236.)),
            (meters(6000.), kmh(224.)),
            (meters(7000.), kmh(212.)),
            (meters(8000.), kmh(200.)),
            (meters(9000.), kmh(188.)),
            (meters(10000.), kmh(177.)),
            (meters(12000.), kmh(154.)),
        ],
    }),
    // 3D manual, page 4.5.3.2. The manual recommends the airbrakes at high speeds only
    // in an emergency.
    max_airbrake_speed: Some(kmh(275.)),
    // 3D manual, page 5.3.2.2, which shows a measurement of the DFVLR and the Idaflieg in
    // August 1987. A handwritten note says that it is provisional. The points are on the
    // best curve at each speed. The other two variants have the same span, so they use
    // the same polar.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(95.), mps(0.49)),
            (kmh(130.), mps(0.76)),
            (kmh(170.), mps(1.36)),
        ],
        kg(738.),
    ))
};

/// The values that the 3D and the 3DT share.
const BASE_3D_3DT: PresetConfiguration = PresetConfiguration {
    // 3D manual, page 2.2, and LBA 847 DT, page 4
    max_winch_launch_speed: Some(kmh(150.)),
    // 3D manual, page 2.7, and LBA 847 DT, page 4
    center_of_gravity_limits: center_of_gravity_limits(20., 200.),
    ..BASE
};

const NIMBUS_3D: PresetConfiguration = PresetConfiguration {
    // 3D manual, page 2.6
    max_takeoff_mass: Some(kg(750.)),
    // 3D manual, page 4.5.4.1, with two persons. It is 90 km/h with one person.
    min_approach_speed: Some(kmh(100.)),
    // 3D manual, page 2.2 (maximum speeds)
    flaps: flaps(
        650.,
        &[
            flap("-2", Some(160.), 275.),
            flap("-1", Some(140.), 275.),
            flap("0", Some(100.), 160.),
            flap("+1", Some(85.), 160.),
            flap("+2", None, 160.),
            flap("L", None, 140.),
        ],
    ),
    // 3D manual, page 4.5.6.2A, for the capacity of the fin tank
    water_tanks: Some(const { &[WING_TANK, fin_tank(8., Some(120))] }),
    ..BASE_3D_3DT
};

const NIMBUS_3DT: PresetConfiguration = PresetConfiguration {
    // LBA 847 DT, page 4
    max_takeoff_mass: Some(kg(800.)),
    flaps: flaps(
        750.,
        &[
            flap("-2", Some(170.), 275.),
            flap("-1", Some(150.), 275.),
            flap("0", Some(105.), 160.),
            flap("+1", Some(90.), 160.),
            flap("+2", None, 160.),
            flap("L", None, 140.),
        ],
    ),
    // BGA sheet, for the capacity and the arm of the fin tank
    water_tanks: Some(const { &[WING_TANK, fin_tank(5., None)] }),
    ..BASE_3D_3DT
};

/// The wing with the optional tips for 25.6 m.
///
/// No source gives a polar or a wing area for this span. **The polar is only an
/// approximation.** It is the polar for 24.6 m at the same mass. This is an exception
/// to the rule that a configuration does not use the polar of another span. The real
/// sink rates are probably a little lower at low speeds. The stall speed is also the one
/// of 24.6 m.
///
/// The limits are the same. The certificates give them for both spans (LBA 373, page
/// 3, and LBA 847 DT, pages 3 and 4), and revision 3 for these tips does not change the
/// limitations in the 3D manual (page 0.1.4).
const fn with_25_6m_tips(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "25-6m",
        name: Some("25.6 m"),
        wing_area: None,
        // DMSt, page 1
        dmst_index: Some(121.),
        // OLC
        olc_handicap: Some(121.),
        ..configuration
    }
}

/// The loading of all variants.
///
/// - Arms of the seats: BGA sheet. The Nimbus 4D has almost the same arms.
/// - Trim ballast: 3D manual, page 6.2.2. The preset has the holder below the front
///   instrument panel. A second holder on the right side of the front control stick
///   takes three plates of 3.9 kg, with an arm of -1960 mm. Both holders are options.
///   The manufacturer offers them for all variants (technical notes 373-2 and 847-1).
const LOADING: Preset = Preset {
    seats: Some(Seats::Tandem {
        front_arm: Some(mm(-1468.)),
        rear_arm: Some(mm(-339.)),
    }),
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(3. * 3.5),
        piece_mass: Some(kg(3.5)),
        arm: Some(mm(-2210.)),
    }),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "Nimbus 3D",
    presets: &[
        Preset {
            id: "nimbus-3d",
            name: "Nimbus 3D",
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(485.)),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(415),
                    ..NIMBUS_3D
                },
                PresetConfiguration {
                    weglide_id: Some(577),
                    ..with_25_6m_tips(NIMBUS_3D)
                },
            ],
            ..LOADING
        },
        Preset {
            id: "nimbus-3dt",
            name: "Nimbus 3DT",
            // LBA 847 DT, pages 2 and 3
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // LBA 847 DT, page 4, for the upper tank. The BGA sheet gives 15 L of usable
                // fuel for this tank. The certificate gives 1.5 L of unusable fuel for both
                // tanks together. A lower tank of 14 L is an option, in addition to the
                // upper tank or in place of it (page 5).
                capacity: Some(liters(16. - 1.)),
                consumption_per_hour: None,
                // BGA sheet
                arm: Some(mm(291.)),
            }),
            configurations: &[
                PresetConfiguration {
                    weglide_id: Some(417),
                    ..NIMBUS_3DT
                },
                PresetConfiguration {
                    weglide_id: Some(579),
                    ..with_25_6m_tips(NIMBUS_3DT)
                },
            ],
            ..LOADING
        },
        Preset {
            id: "nimbus-3dm",
            name: "Nimbus 3DM",
            // Company page
            typical_empty_mass: Some(kg(610.)),
            // LBA 847 DM, pages 2 and 3
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // LBA 847 DM, page 4: fuselage tank plus two wing tanks minus unusable fuel
                capacity: Some(liters(14.3 + 2. * 18.3 - 0.9)),
                consumption_per_hour: None,
                arm: None,
            }),
            configurations: &[PresetConfiguration {
                weglide_id: Some(416),
                // LBA 847 DM, page 3
                max_takeoff_mass: Some(kg(820.)),
                // LBA 847 DM, page 3. The certificate gives no speed for a winch launch,
                // and the aircraft has only a nose hook.
                max_winch_launch_speed: None,
                flaps: flaps(
                    750.,
                    &[
                        flap("-2", Some(170.), 275.),
                        flap("-1", Some(150.), 275.),
                        flap("0", Some(105.), 180.),
                        flap("+1", Some(90.), 160.),
                        flap("+2", None, 160.),
                        flap("L", None, 140.),
                    ],
                ),
                // LBA 847 DM, page 4
                center_of_gravity_limits: center_of_gravity_limits(70., 230.),
                // A fin tank is an option (LBA 847 DM, page 3). No available source gives
                // its capacity.
                water_tanks: Some(&[WING_TANK]),
                ..BASE
            }],
            ..LOADING
        },
    ],
};
