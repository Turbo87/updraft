use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "T manual": Flight Manual Arcus T, October 2010, revision 1, November 2011
// - "M manual": Flight Manual Arcus M according to Modification Bulletin
//   A532-4, sales designation Arcus M-20, May 2020, revision 3, April 2022
// - "Old M manual": Flight Manual Arcus M, October 2012
// - "T maintenance manual": Maintenance Manual Arcus T, October 2010, revision
//   1, November 2011
// - "M maintenance manual": Maintenance Manual Arcus M, October 2012
// - "EASA.A.532": Type certificate data sheet EASA.A.532, issue 06, November
//   2020
// - "E product page": Arcus E, Schempp-Hirth, archived on 2016-01-18
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The flight manuals have the same page numbers. A page number without the name
// of a manual is valid for the T manual and the M manual.
//
// The presets have the limits of aircraft with Modification Bulletin A532-4,
// which Schempp-Hirth sells as Arcus "20". Comments name the limits of the other
// aircraft. For aircraft with this bulletin, only the flight manual of the Arcus
// M was available, and no maintenance manual.
//
// No manual of the Arcus was available. It has the same wing as the Arcus T and
// the Arcus M (EASA.A.532, pages 4, 5, 10, 11, and 16). The Arcus therefore has
// the values of their manuals, except the limits in EASA.A.532. The T manual also
// covers the operation as a sailplane without the engine (page 1.4.2).

/// The values that all variants share. Winglets are a standard part of the wing.
/// The Arcus E and the Arcus J have the same wing with another drive.
const SAME_WING: PresetConfiguration = PresetConfiguration {
    id: "default",
    // EASA.A.532, pages 5, 11, and 16
    wing_area: Some(m2(15.59)),
    // DMSt, page 8
    dmst_index: Some(120.),
    // OLC
    olc_handicap: Some(119.),
    ..PresetConfiguration::with_polar(Polar::from_coefficients((0.91, -1.43, 1.12), kg(700.)))
};

/// The values that the Arcus, the Arcus T, and the Arcus M share.
const BASE: PresetConfiguration = PresetConfiguration {
    // EASA.A.532, pages 7, 13, and 17. The limit without Modification Bulletin
    // A532-4 is 750 kg for the Arcus and 800 kg for the other two.
    max_takeoff_mass: Some(kg(850.)),
    // Page 6.2.5 (capacity and arm of the wing tanks), page 4.5.6.1 (dump time
    // of the wing tanks), page 4.5.6.3 (capacity of the tail tank), page 4.5.6.4
    // (dump time of the tail tank), and page 6.2.8 (arm of the tail tank). The
    // tail tank is an option.
    water_tanks: Some(&[
        WaterTank {
            name: "Wing",
            capacity: liters(185.),
            dump_time: Some(seconds(210)),
            arm: Some(mm(-17.)),
        },
        WaterTank {
            name: "Tail",
            capacity: liters(11.),
            dump_time: Some(seconds(120)),
            arm: Some(mm(5292.)),
        },
    ]),
    // Page 2.3
    min_approach_speed: Some(kmh(105.)),
    // Page 2.2.1, and EASA.A.532, page 17, for the Arcus
    vra: Some(kmh(180.)),
    va: Some(kmh(180.)),
    max_winch_launch_speed: Some(kmh(150.)),
    max_aerotow_speed: Some(kmh(180.)),
    max_landing_gear_speed: Some(kmh(180.)),
    // Page 2.15. Page 4.5.7.1 of the T manual gives 270 km/h at 3000 m.
    vne: Some(Vne {
        speed: kmh(280.),
        constant_up_to: Some(meters(3000.)),
        table: &[
            (meters(4000.), kmh(263.)),
            (meters(5000.), kmh(245.)),
            (meters(6000.), kmh(232.)),
            (meters(7000.), kmh(220.)),
            (meters(8000.), kmh(207.)),
            (meters(9000.), kmh(195.)),
            (meters(10000.), kmh(182.)),
        ],
    }),
    // Page 4.5.3.2
    max_airbrake_speed: Some(kmh(280.)),
    ..SAME_WING
};

/// Page 5.2.2, for flap +2 with retracted airbrakes and the center of gravity at
/// the front.
///
/// The manuals give the speed for flap L only with extended airbrakes. They also
/// permit flap +2 for the landing (page 4.5.4.1). The speeds with the center of
/// gravity at the rear are 13 and 14 km/h lower, but the airspeed indication
/// oscillates heavily there.
const fn stall_speed(speed: f64, mass: f64) -> Option<StallSpeed> {
    Some(StallSpeed {
        speed: kmh(speed),
        mass: Some(kg(mass)),
    })
}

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

/// Page 2.7 for the Arcus T and the Arcus M, and EASA.A.532, page 17, for the
/// Arcus. Without the engine, the forward limit is 55 mm for the Arcus T and 75 mm
/// for the Arcus M (EASA.A.532, pages 7 and 13).
const fn center_of_gravity_limits(forward: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(290.),
    }))
}

/// The values that the Arcus and the Arcus T share.
const ARCUS_T: PresetConfiguration = PresetConfiguration {
    stall_speed: stall_speed(82., 800.),
    // T manual, page 4.5.3.3 (switch speeds) and page 2.2.1 (maximum speeds)
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(625.)),
        settings: &[
            flap("S", Some(175.), 280.),
            flap("-2", Some(155.), 280.),
            flap("-1", Some(130.), 280.),
            flap("0", Some(105.), 280.),
            flap("+1", Some(90.), 180.),
            flap("+2", Some(83.), 180.),
            flap("L", None, 180.),
        ],
    }),
    ..BASE
};

/// The loading of the Arcus, the Arcus T, and the Arcus M.
const LOADING: Preset = Preset {
    // T maintenance manual and M maintenance manual, page 6.6.2. The fuselage of
    // the Arcus has the same length (EASA.A.532, pages 5, 11, and 16).
    seats: Some(Seats::Tandem {
        front_arm: Some(mm(-1468.)),
        rear_arm: Some(mm(-308.)),
    }),
    // Page 6.2.2. This is the holder below the front instrument panel. A second
    // holder on the right side of the mounting frame of the front control stick
    // takes three other plates of 3.9 kg with an arm of -1953 mm. Both holders are
    // options.
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(3. * 3.7),
        piece_mass: Some(kg(3.7)),
        arm: Some(mm(-2153.)),
    }),
    ..Preset::EMPTY
};

/// The seats of the variants without a source for the arms.
const SEATS: Option<Seats> = Some(Seats::Tandem {
    front_arm: None,
    rear_arm: None,
});

pub(crate) const FAMILY: Family = Family {
    name: "Arcus",
    presets: &[
        Preset {
            id: "arcus",
            name: "Arcus",
            alternative_names: &["Arcus S"],
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(430.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(337),
                // 50 mm without Modification Bulletin A532-4
                center_of_gravity_limits: center_of_gravity_limits(55.),
                ..ARCUS_T
            }],
            ..LOADING
        },
        Preset {
            id: "arcus-m",
            name: "Arcus M",
            alternative_names: &["Arcus M-20"],
            // EASA.A.532, page 10, and M manual, page 2.4
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            // The fuselage tank. One or two wing tanks with 12.5 L of usable fuel
            // each (M manual, page 2.4) and an arm of 145 mm (M maintenance manual,
            // page 6.6.2) are an option.
            fuel: Some(Fuel {
                // M manual, page 2.4: total minus unusable fuel. The placard on
                // page 2.15 and EASA.A.532, page 12, give the 15.9 L of the Arcus
                // T.
                capacity: Some(liters(14.5 - 0.5)),
                // M manual, page 5.3.2.3
                consumption_per_hour: Some(liters(24.5)),
                // M maintenance manual, page 6.6.2
                arm: Some(mm(492.)),
            }),
            typical_empty_mass: Some(kg(500.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(339),
                stall_speed: stall_speed(85., 850.),
                // M manual, page 4.5.3.3 (switch speeds) and page 2.2.1 (maximum
                // speeds)
                flaps: Some(Flaps::Settings {
                    reference_mass: Some(kg(665.)),
                    settings: &[
                        flap("S", Some(180.), 280.),
                        flap("-2", Some(160.), 280.),
                        flap("-1", Some(134.), 280.),
                        flap("0", Some(108.), 280.),
                        flap("+1", Some(93.), 180.),
                        flap("+2", Some(86.), 180.),
                        flap("L", None, 180.),
                    ],
                }),
                // 100 mm without Modification Bulletin A532-4 (old M manual, page
                // 2.7)
                center_of_gravity_limits: center_of_gravity_limits(95.),
                ..BASE
            }],
            ..LOADING
        },
        Preset {
            id: "arcus-t",
            name: "Arcus T",
            alternative_names: &["Arcus T-20"],
            // EASA.A.532, page 4, and T manual, page 2.4
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // T manual, page 2.4: total minus unusable fuel
                capacity: Some(liters(15.9 - 0.2)),
                // T manual, page 5.3.2.3
                consumption_per_hour: Some(liters(16.)),
                // T maintenance manual, page 6.6.2
                arm: Some(mm(492.)),
            }),
            typical_empty_mass: Some(kg(470.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(340),
                center_of_gravity_limits: center_of_gravity_limits(75.),
                ..ARCUS_T
            }],
            ..LOADING
        },
        // No flight manual was available for the Arcus E and the Arcus J, and
        // EASA.A.532 does not contain them. Their limits are not in the presets.
        Preset {
            id: "arcus-e",
            name: "Arcus E",
            // E product page
            typical_empty_mass: Some(kg(615.)),
            seats: SEATS,
            // Product page of Lange Aviation, retrieved on 2026-12-13. Lange
            // installs the electric drive in the Arcus.
            engine: Some(Engine::SelfLaunch(Drive::Electric)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(338),
                ..SAME_WING
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "arcus-j",
            name: "Arcus J",
            seats: SEATS,
            // Airbus, "How Blue Condor will accelerate Airbus' first
            // hydrogen-powered test flights", July 2022. Desert Aerospace
            // converts the Arcus M to the Arcus J.
            engine: Some(Engine::SelfLaunch(Drive::Jet)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(616),
                ..SAME_WING
            }],
            ..Preset::EMPTY
        },
    ],
};
