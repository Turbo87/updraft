use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "ASH 26 manual": Flight Manual ASH 26, July 1995, German edition
// - "E manual": Flight Manual ASH 26 E, July 1995, with technical note 15,
//   January 2008
// - "E maintenance manual": Maintenance Manual ASH 26 E, January 1995. Later
//   technical notes do not change the values that the presets use.
// - "Brochure": Brochure ASH 26 E and ASH 26, Alexander Schleicher, July 2003
// - "LBA 383": German type certificate data sheet 383, ASH 26, issue 3, May
//   1999, which has no printed page numbers. The comments count the title page
//   as page 1.
// - "LBA 883": German type certificate data sheet 883, ASH 26 E, issue 6, March
//   2004
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The complete manuals of the ASH 26 were not available. The pages of its flight
// manual come from the technical notes (TN) of the manufacturer, which contain
// the amended pages. The comments name the technical note of each page.
//
// The other values of the ASH 26 come from the manuals of the E. Both variants
// have the same wing and the same fuselage, and technical note 1 of the ASH 26
// permits the installation of the engine.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// Both variants can also have winglets with the same span (ASH 26 manual, page
// 1.5, TN 4, and E manual, page 1.5). They have no configuration, because the
// DMSt list, the OLC list, and WeGlide do not distinguish them.

/// The values that both variants share.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    // ASH 26 manual, page 1.5 (TN 4), and E manual, page 1.5
    wing_area: Some(m2(11.68)),
    // DMSt, page 2
    dmst_index: Some(119.),
    // OLC
    olc_handicap: Some(118.),
    // ASH 26 manual, page 1.5 (TN 4), and E manual, page 2.8
    max_takeoff_mass: Some(kg(525.)),
    // E manual, page 5.4, flap L
    stall_speed: Some(StallSpeed {
        speed: kmh(62.),
        mass: Some(kg(420.)),
    }),
    // Page 2.6 of both flight manuals (TN 2 for the ASH 26)
    min_approach_speed: Some(kmh(90.)),
    // LBA 383, page 3, and E manual, page 2.3
    vra: Some(kmh(184.)),
    va: Some(kmh(184.)),
    // ASH 26 manual, page 2.9 (TN 2), and E manual, page 2.4
    max_winch_launch_speed: Some(kmh(130.)),
    // The same pages. The limit is 160 km/h for an aircraft without the optional
    // lower airbrake panels of technical note 2 (ASH 26) or 3 (E). LBA 383, page
    // 3, and LBA 883, page 3, give only this higher limit.
    max_aerotow_speed: Some(kmh(150.)),
    // Page 2.5 of both flight manuals (TN 2 for the ASH 26)
    max_landing_gear_speed: Some(kmh(184.)),
    // E manual, pages 4.32 and 4.33. The table of the manual has steps. For example,
    // 230 km/h is the limit for all altitudes between 3000 and 5000 m. The manual
    // also says that the limits above 3000 m are a constant true airspeed of
    // 300 km/h.
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: Some(meters(3000.)),
        table: &[
            (meters(5000.), kmh(230.)),
            (meters(7000.), kmh(210.)),
            (meters(9000.), kmh(185.)),
            (meters(11000.), kmh(165.)),
            (meters(13000.), kmh(140.)),
        ],
    }),
    // E manual, page 2.9, as the speed for the load factor with extended airbrakes
    max_airbrake_speed: Some(kmh(270.)),
    // LBA 383, page 3, and E manual, page 2.4 (maximum speeds), and E manual, page
    // 5.13 (switch speeds). The diagram with the switch speeds gives no lower end
    // for setting 4 and does not show setting L.
    //
    // E manual, page 2.4, also gives 270 km/h for a setting W. The flap lever does
    // not have this setting (page 7.4).
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(400.)),
        settings: &[
            flap("1", Some(159.), 270.),
            flap("2", Some(113.), 270.),
            flap("3", Some(76.), 270.),
            flap("4", None, 160.),
            flap("L", None, 140.),
        ],
    }),
    // E manual, page 5.12, the calculated curve for 34.6 kg/m². The diagram in the
    // German edition has the name ASH 26.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.49)),
            (kmh(130.), mps(0.82)),
            (kmh(170.), mps(1.56)),
        ],
        kg(34.6 * 11.68),
    ))
};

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

const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

/// E maintenance manual, page 6.19 (arm).
const fn wing_tank(capacity: f64, dump_time: u64) -> WaterTank {
    WaterTank {
        name: "Wing",
        capacity: liters(capacity),
        dump_time: Some(seconds(dump_time)),
        arm: Some(mm(201.)),
    }
}

/// The loading of both variants. All arms and masses come from the E maintenance
/// manual.
///
/// Optional trim plates of 1 kg in front of the pedals are not in the preset,
/// because the available pages do not give their maximum mass (E manual, page
/// 7.28). Their arm is -1800 mm (page 6.19).
const LOADING: Preset = Preset {
    // Page 6.17. The arm depends on the mass of the pilot. This is the formula of
    // the manual for 85 kg. The arm is -570 mm for 50 kg and -530 mm for 110 kg.
    seats: Some(Seats::One {
        arm: Some(mm(0.6667 * 85. - 603.3)),
    }),
    // Page 6.19
    baggage_arm: Some(mm(160.)),
    // Page 6.19
    removable_equipment: &[
        // The bottle of 3 L
        Equipment {
            name: "Oxygen bottle",
            mass: kg(4.4),
            arm: Some(mm(280.)),
        },
        // An approximate mass. The fin can hold a battery or a trim weight of up to
        // 6 kg (page 6.20, TN 18).
        Equipment {
            name: "Fin battery",
            mass: kg(1.8),
            arm: Some(mm(4581.)),
        },
        Equipment {
            name: "Barograph",
            mass: kg(1.5),
            arm: Some(mm(1938.)),
        },
    ],
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "ASH 26",
    presets: &[
        Preset {
            id: "ash-26",
            name: "ASH 26",
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(270.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(91),
                // LBA 383, page 3
                center_of_gravity_limits: center_of_gravity_limits(250., 390.),
                // Brochure, page 4 (capacity), and E manual, page 4.31 (dump time).
                // The E manual, page 6.7, gives approximately 150 L for the same
                // four water bags. Its loading table on page 6.5 shows that they
                // can hold at least 155 L.
                water_tanks: Some(&[wing_tank(155., 340)]),
                ..BASE
            }],
            ..LOADING
        },
        Preset {
            id: "ash-26-e",
            name: "ASH 26 E",
            // LBA 883, page 1, and E manual, page 2.11 (fuel)
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            // The fuselage tank. One or two wing tanks with 15 L each are an option
            // (E manual, page 2.10).
            fuel: Some(Fuel {
                // E manual, page 2.10: total minus unusable fuel
                capacity: Some(liters(16. - 0.7)),
                // E manual, page 5.10, for climbs with takeoff power in 15 of 60
                // minutes. The consumption is 9.7 L/h in cruise (page 5.11).
                consumption_per_hour: Some(liters(16.)),
                // E maintenance manual, page 6.19
                arm: Some(mm(304.)),
            }),
            typical_empty_mass: Some(kg(360.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(92),
                // E manual, page 2.9
                center_of_gravity_limits: center_of_gravity_limits(290., 410.),
                // E manual, page 6.7 (capacity). With two optional water bags in the
                // inner wings, the capacity is approximately 150 L. They replace the
                // wing tanks for fuel, and the page permits them only without the
                // engine.
                //
                // The dump time is the capacity divided by the mean rate of 0.5 L/s
                // (page 4.31). The same page gives 340 s for full tanks, which fits
                // only four water bags at this rate.
                water_tanks: Some(&[wing_tank(60., 60 * 2)]),
                ..BASE
            }],
            ..LOADING
        },
    ],
};
