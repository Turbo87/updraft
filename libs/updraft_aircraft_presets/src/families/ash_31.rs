use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "Flight manual": Flight Manual ASH 31 Mi, October 2011. Technical notes 2 to
//   17 do not change the values that the preset uses.
// - "Maintenance manual": Maintenance Manual ASH 31 Mi, October 2011, with
//   technical note 5, April 2015
// - "EASA.A.538": Type certificate data sheet EASA.A.538, issue 02, August 2026
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// A page number without the name of a document is valid for the flight manual.
//
// All arms have the same datum: the leading edge of the wing at the root rib.

/// The values that both spans share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // Pages 6.7 to 6.9 (capacity), page 4.31 (dump time), and maintenance manual,
        // page 6.20 (arm). Water tanks are an option. These are the long water bags.
        // With fuel tanks in the wing, the aircraft has only the outer water bags
        // with 60 L.
        water_tanks: Some(
            const {
                &[WaterTank {
                    name: "Wing",
                    capacity: liters(140.),
                    dump_time: Some(seconds(360)),
                    arm: Some(mm(201.)),
                }]
            },
        ),
        // Page 5.4, flap L. The table does not distinguish the spans. The manual says
        // that this mass is possible only without the engine.
        stall_speed: Some(StallSpeed {
            speed: kmh(66.),
            mass: Some(kg(510.)),
        }),
        // Page 2.5
        min_approach_speed: Some(kmh(105.)),
        // Page 2.3
        vra: Some(kmh(200.)),
        va: Some(kmh(200.)),
        max_winch_launch_speed: Some(kmh(130.)),
        // Page 2.4
        max_aerotow_speed: Some(kmh(160.)),
        max_landing_gear_speed: Some(kmh(200.)),
        // Page 4.32. The table of the manual has steps. For example, 259 km/h is the
        // limit for all altitudes between 3500 and 5000 m. The manual also gives a
        // constant true airspeed of 270 km/h above 3500 m, but the limits of the table
        // are true airspeeds of more than 330 km/h.
        vne: Some(Vne {
            speed: kmh(270.),
            constant_up_to: Some(meters(3500.)),
            table: const {
                &[
                    (meters(5000.), kmh(259.)),
                    (meters(7000.), kmh(231.)),
                    (meters(9000.), kmh(206.)),
                    (meters(11000.), kmh(182.)),
                    (meters(13000.), kmh(159.)),
                ]
            },
        }),
        // Page 2.9, as the speed for the load factor with extended airbrakes
        max_airbrake_speed: Some(kmh(270.)),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The flap settings. Page 2.3 (maximum speeds).
///
/// The switch speeds are the lines in the diagrams on page 5.15 (21 m) and page
/// 5.16 (18 m). The diagrams have one range for the settings 5 and 6, without a
/// lower end. They do not show setting L.
const fn flap_settings(switch_speeds: [f64; 4]) -> [FlapSetting; 7] {
    const fn setting(name: &'static str, switch_speed: Option<f64>, max_speed: f64) -> FlapSetting {
        FlapSetting {
            name,
            switch_speed: match switch_speed {
                Some(speed) => Some(kmh(speed)),
                None => None,
            },
            max_speed: Some(kmh(max_speed)),
        }
    }

    let [first, second, third, fourth] = switch_speeds;
    [
        setting("1", Some(first), 270.),
        setting("2", Some(second), 270.),
        setting("3", Some(third), 270.),
        setting("4", Some(fourth), 270.),
        setting("5", None, 160.),
        setting("6", None, 160.),
        setting("L", None, 140.),
    ]
}

const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

pub(crate) const FAMILY: Family = Family {
    name: "ASH 31",
    presets: &[Preset {
        id: "ash-31",
        name: "ASH 31 Mi",
        alternative_names: &["ASH 31"],
        // Maintenance manual, page 6.18. The arm depends on the mass of the pilot.
        // This is the formula of the manual for 85 kg. The arm is -570 mm for 50 kg
        // and -530 mm for 110 kg.
        seats: Some(Seats::One {
            arm: Some(mm(0.6667 * 85. - 603.3)),
        }),
        // Maintenance manual, page 6.20
        baggage_arm: Some(mm(160.)),
        // Page 7.37 (mass) and maintenance manual, page 6.20 (arm). The optional bag
        // in the engine compartment. The manual requires this mass also for an empty
        // bag.
        //
        // The manuals give no mass for the oxygen bottle of 3 L. Its arm is 280 mm
        // (maintenance manual, page 6.20).
        removable_equipment: &[Equipment {
            name: "Baggage bag",
            mass: kg(2.),
            arm: Some(mm(2410.)),
        }],
        // EASA.A.538, page 5, and page 2.10 (fuel)
        engine: Some(Engine::SelfLaunch(Drive::Petrol)),
        // The fuselage tank. One or two wing tanks with 15 L each are an option (page
        // 2.10, and maintenance manual, page 2.36).
        fuel: Some(Fuel {
            // Page 2.10: total minus unusable fuel
            capacity: Some(liters(16. - 0.7)),
            // Pages 5.11 and 5.12, for climbs with 19 L/h at takeoff power for 9
            // minutes and 13 L/h at maximum continuous power for 57 minutes. The
            // consumption is 12 L/h in cruise.
            consumption_per_hour: Some(liters((19. * 9. + 13. * 57.) / (9. + 57.))),
            // Maintenance manual, page 6.20
            arm: Some(mm(304.)),
        }),
        typical_empty_mass: Some(kg(430.)),
        configurations: &[
            PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                weglide_id: Some(74),
                // Page 1.5
                wing_area: Some(m2(11.83)),
                // DMSt, page 2
                dmst_index: Some(120.),
                // OLC
                olc_handicap: Some(120.),
                // Page 2.8
                max_takeoff_mass: Some(kg(630.)),
                center_of_gravity_limits: center_of_gravity_limits(290., 410.),
                flaps: Some(Flaps::Settings {
                    reference_mass: Some(kg(500.)),
                    settings: &flap_settings([170., 129., 104., 86.]),
                }),
                // Page 5.14
                ..base(Polar::from_points(
                    [
                        (kmh(90.), mps(0.53)),
                        (kmh(130.), mps(0.73)),
                        (kmh(170.), mps(1.28)),
                    ],
                    kg(500.),
                ))
            },
            PresetConfiguration {
                id: "21m",
                name: Some("21 m"),
                weglide_id: Some(406),
                // Page 1.5
                wing_area: Some(m2(13.16)),
                // DMSt, page 1
                dmst_index: Some(124.),
                // OLC
                olc_handicap: Some(123.),
                // Page 2.8
                max_takeoff_mass: Some(kg(700.)),
                center_of_gravity_limits: center_of_gravity_limits(290., 380.),
                flaps: Some(Flaps::Settings {
                    reference_mass: Some(kg(510.)),
                    settings: &flap_settings([168., 124., 98., 81.]),
                }),
                // Page 5.14
                ..base(Polar::from_points(
                    [
                        (kmh(90.), mps(0.46)),
                        (kmh(130.), mps(0.73)),
                        (kmh(170.), mps(1.36)),
                    ],
                    kg(510.),
                ))
            },
        ],
        // The preset has no trim ballast, because the manuals do not give the maximum
        // mass for the plates in front of the pedals. One plate has 1.16 kg (page
        // 7.35) and an arm of -1800 mm (maintenance manual, page 6.20). The fin can
        // hold up to 6 kg with an arm of 4581 mm (maintenance manual, pages 6.20 and
        // 6.21).
        ..Preset::EMPTY
    }],
};
