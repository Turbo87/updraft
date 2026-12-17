use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "4D manual": Flight Manual Nimbus-4D, October 1994. The amendments up to
//   November 2004 do not change the pages that the presets use, except for serial
//   number 1.
// - "4D maintenance manual": Maintenance Manual Nimbus-4D, December 1994
// - "4DM manual": Flight Manual Nimbus-4DM, May 1995, without revisions. Only 14
//   pages were available.
// - "4DM maintenance manual": Maintenance Manual Nimbus-4DM, May 1995, revision 1,
//   June 1996. Only the mass diagram and the page with the lever arms were
//   available. The copy of the page with the lever arms has no page number.
// - "4DM brochure": Nimbus-4 D/DT/DM, Schempp-Hirth, June 2007. The page numbers
//   include the title page.
// - "EASA.A.063": Type certificate data sheet EASA.A.063, issue 06, February 2026
// - "4DT web page": Nimbus-4DT, Schempp-Hirth, archived on 2001-07-20
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// No manual of the 4DT was available. It has the wing and the length of the
// fuselage of the 4D and the 4DM (EASA.A.063, pages 25, 33, and 47). The values of
// these parts come from the manuals of the other two variants.
//
// The 4D and the 4DM can have a longer fuselage of 8.73 m with another cockpit
// (EASA.A.063, pages 25, 30, 47, and 50). These aircraft are known as 4DL and 4DLM.
// They have no preset. Their manuals were not available, and the arms of the seats
// are not valid for them.

/// The polar curves for 600 kg and 750 kg. 4D manual, page 5.3.2.2.
///
/// All variants have the same wing. The variants with an engine use the curve for
/// 750 kg, because their empty mass is higher.
const POLAR_600KG: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.42)),
        (kmh(130.), mps(0.77)),
        (kmh(170.), mps(1.52)),
    ],
    kg(600.),
);
const POLAR_750KG: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.49)),
        (kmh(130.), mps(0.69)),
        (kmh(170.), mps(1.28)),
    ],
    kg(750.),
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

const fn center_of_gravity_limits(forward: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(260.),
    }))
}

/// The values that all variants share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        // EASA.A.063, page 47 for the 4D, page 33 for the 4DT, and page 25 for the 4DM
        wing_area: Some(m2(17.96)),
        // DMSt, page 1
        dmst_index: Some(123.),
        // OLC
        olc_handicap: Some(123.),
        // 4D manual, page 4.5.6.1 (capacity and dump time of the wing tanks), page
        // 4.5.6.4 (dump time of the fin tank), and page 6.2.8 (capacity of the fin tank).
        // 4D maintenance manual, page 6.6.2 (arms). The 4DM maintenance manual gives the
        // same arms. The dump time of the wing tanks is the upper end of the range from 2
        // to 3 minutes. The dump time of the fin tank is an upper limit. The fin tank is
        // an option.
        water_tanks: Some(
            const {
                &[
                    WaterTank {
                        name: "Wing",
                        capacity: liters(2. * 80.),
                        dump_time: Some(seconds(180)),
                        arm: Some(mm(43.)),
                    },
                    WaterTank {
                        name: "Tail",
                        capacity: liters(11.),
                        dump_time: Some(seconds(60)),
                        arm: Some(mm(5270.)),
                    },
                ]
            },
        ),
        // 4D manual, page 5.2.2, for flap +2 with retracted airbrakes. The manual gives
        // the speed for flap L only with extended airbrakes. It is 76 km/h. The manual
        // also gives 60 to 65 km/h at 726 kg with the center of gravity at the rear, but
        // the airspeed indication oscillates there. The 4DM brochure, page 5, gives
        // about 78 km/h at 820 kg, which agrees with this value.
        stall_speed: Some(StallSpeed {
            speed: kmh(75.),
            mass: Some(kg(750.)),
        }),
        // 4D manual, page 2.2, 4DM manual, page 2.2.1, and EASA.A.063, page 35, for the
        // 4DT
        vra: Some(kmh(180.)),
        va: Some(kmh(180.)),
        max_winch_launch_speed: Some(kmh(150.)),
        max_aerotow_speed: Some(kmh(180.)),
        max_landing_gear_speed: Some(kmh(180.)),
        ..PresetConfiguration::with_polar(polar)
    }
}

const NIMBUS_4D: PresetConfiguration = PresetConfiguration {
    // Page 2.6
    max_takeoff_mass: Some(kg(750.)),
    // Page 2.3
    min_approach_speed: Some(kmh(100.)),
    // Page 4.5.7.1. The manual has a table with lower speeds above 3000 m. The
    // calculation with a constant true airspeed repeats it.
    vne: Some(Vne {
        speed: kmh(275.),
        constant_up_to: Some(meters(3000.)),
        table: &[],
    }),
    // Page 4.5.3.2
    max_airbrake_speed: Some(kmh(275.)),
    // Page 4.5.3.3 (switch speeds) and page 2.2 (maximum speeds)
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(600.)),
        settings: &[
            flap("-2", Some(160.), 275.),
            flap("-1", Some(115.), 275.),
            flap("0", Some(80.), 180.),
            flap("+1", None, 160.),
            flap("+2", None, 160.),
            flap("L", None, 160.),
        ],
    }),
    // Page 2.7
    center_of_gravity_limits: center_of_gravity_limits(75.),
    ..base(POLAR_600KG)
};

/// The values that the 4DT and the 4DM share.
const POWERED: PresetConfiguration = PresetConfiguration {
    // 4DM manual, page 2.2.1, and EASA.A.063, page 35, for the 4DT. The available
    // pages do not say how the speed decreases with altitude.
    vne: Some(Vne {
        speed: kmh(285.),
        constant_up_to: None,
        table: &[],
    }),
    // 4DM manual, page 4.5.3.2. The 4DT has the same wing and the same V<sub>NE</sub>.
    max_airbrake_speed: Some(kmh(285.)),
    // 4DM manual, page 4.5.3.3 (switch speeds) and page 2.2.1 (maximum speeds).
    // EASA.A.063, page 35, gives the same maximum speeds for the 4DT.
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(800.)),
        settings: &[
            flap("-2", Some(185.), 285.),
            flap("-1", Some(130.), 285.),
            flap("0", Some(90.), 180.),
            flap("+1", None, 160.),
            flap("+2", None, 160.),
            flap("L", None, 160.),
        ],
    }),
    ..base(POLAR_750KG)
};

/// The loading of the fuselage with 8.62 m.
///
/// - Arms: 4D maintenance manual, page 6.6.2. The 4DM maintenance manual gives the
///   same arms.
/// - Mass of the trim ballast: 4D manual, page 6.2.2. The preset has the holder on
///   the right side of the front control stick. A second holder on the left side
///   takes three more plates with the same mass and the same arm. Both holders are
///   options.
const LOADING: Preset = Preset {
    seats: Some(Seats::Tandem {
        front_arm: Some(mm(-1463.)),
        rear_arm: Some(mm(-353.)),
    }),
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(3. * 3.9),
        piece_mass: Some(kg(3.9)),
        arm: Some(mm(-1916.)),
    }),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "Nimbus 4D",
    presets: &[
        Preset {
            id: "nimbus-4d",
            name: "Nimbus 4D",
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(515.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(391),
                ..NIMBUS_4D
            }],
            ..LOADING
        },
        Preset {
            id: "nimbus-4dt",
            name: "Nimbus 4DT",
            // 4DT web page
            typical_empty_mass: Some(kg(565.)),
            // 4DM brochure, page 4, and EASA.A.063, page 33
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // EASA.A.063, page 34: upper tank minus unusable fuel. A lower tank of
                // 12 L is an option.
                capacity: Some(liters(16. - 1.5)),
                consumption_per_hour: None,
                arm: None,
            }),
            configurations: &[PresetConfiguration {
                weglide_id: Some(393),
                // EASA.A.063, pages 36 and 38, for aircraft from serial number 10 with
                // modification bulletin 868-25. The limit is 800 kg for the other
                // aircraft.
                max_takeoff_mass: Some(kg(820.)),
                // EASA.A.063, page 36
                center_of_gravity_limits: center_of_gravity_limits(75.),
                ..POWERED
            }],
            ..LOADING
        },
        Preset {
            id: "nimbus-4dm",
            name: "Nimbus 4DM",
            // 4DM brochure, page 3, and EASA.A.063, page 25
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // EASA.A.063, page 26: fuselage tank plus one wing tank minus unusable
                // fuel. A second wing tank of 16.5 L is an option.
                capacity: Some(liters(12.3 + 16.5 - 1.3)),
                // 4DM brochure, page 5, in cruise flight
                consumption_per_hour: Some(liters(21.)),
                // 4DM maintenance manual: 380 mm for the fuselage tank and 138 mm for the
                // wing tanks
                arm: Some(mm((12.3 * 380. + 16.5 * 138.) / (12.3 + 16.5))),
            }),
            typical_empty_mass: Some(kg(595.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(392),
                // EASA.A.063, page 27
                max_takeoff_mass: Some(kg(820.)),
                // 4DM manual, page 2.3
                min_approach_speed: Some(kmh(105.)),
                // EASA.A.063, page 28. The forward limit is 75 mm without the engine.
                center_of_gravity_limits: center_of_gravity_limits(105.),
                ..POWERED
            }],
            ..LOADING
        },
    ],
};
