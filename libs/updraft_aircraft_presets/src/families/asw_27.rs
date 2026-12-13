use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Equipment, Family, FlapSetting, Flaps,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "Flight manual": Flight Manual ASW 27, January 1997, with technical notes
//   2 and 4, April 1999
// - "TN 2", "TN 4", "TN 6", "TN 7", "TN 8", and "TN 19": Technical notes of
//   Alexander Schleicher for the ASW 27, with the manual pages that they change.
//   "TN 6, page 2.3" is the page 2.3 that TN 6 puts into the flight manual, and
//   "TN 7, maintenance page 1.6" is a page of the maintenance manual. The TN 7
//   pages were available only in German. The complete maintenance manual was not
//   available.
// - "Web page": ASW 27 / ASW 27 B, Alexander Schleicher, retrieved on 2026-12-13
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// "ASW 27 B" is a sales name and not a variant in the type certificate (TN 6,
// page 1). It is an ASW 27 with integral water tanks (TN 2), higher winglets
// (TN 4), and the flap setting 3a (TN 6). TN 4 and TN 6 became standard with serial
// number 27119, and they are an option for the older aircraft. The limits are the
// same for all of them. The DMSt list, the OLC list, and WeGlide do not distinguish
// the ASW 27 and the B. They do not distinguish the three types of winglets either.
//
// The ASW 27-J with a jet engine is not in the presets, because no certificate
// or manual was available. The ASW 27-18 is the ASG 29.

/// The values that the ASW 27 and the B share. The page numbers without another
/// source are pages of the flight manual.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    weglide_id: Some(12),
    // Page 1.4
    wing_area: Some(m2(9.)),
    // DMSt, page 3
    dmst_index: Some(114.),
    // OLC
    olc_handicap: Some(114.),
    // Page 2.6
    max_takeoff_mass: Some(kg(500.)),
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(210.),
        aft: mm(320.),
    })),
    // Page 5.4, flap L
    stall_speed: Some(StallSpeed {
        speed: kmh(65.),
        mass: Some(kg(300.)),
    }),
    // Page 2.5
    min_approach_speed: Some(kmh(100.)),
    // Pages 2.2 to 2.4
    vra: Some(kmh(215.)),
    va: Some(kmh(215.)),
    max_winch_launch_speed: Some(kmh(130.)),
    max_aerotow_speed: Some(kmh(170.)),
    max_landing_gear_speed: Some(kmh(185.)),
    // Page 4.21
    vne: Some(Vne {
        speed: kmh(285.),
        constant_up_to: Some(meters(2000.)),
        table: &[
            (meters(3000.), kmh(280.)),
            (meters(4000.), kmh(261.)),
            (meters(5000.), kmh(247.)),
            (meters(6000.), kmh(234.)),
            (meters(7000.), kmh(221.)),
            (meters(8000.), kmh(209.)),
            (meters(9000.), kmh(197.)),
            (meters(10000.), kmh(185.)),
            (meters(11000.), kmh(172.)),
            (meters(12000.), kmh(159.)),
        ],
    }),
    // Page 2.7, as the speed for the load factors with extended airbrakes
    max_airbrake_speed: Some(kmh(285.)),
    // Page 5.8. The web page shows the same curve with a higher resolution.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.51)),
            (kmh(130.), mps(0.82)),
            (kmh(170.), mps(1.53)),
        ],
        kg(320.),
    ))
};

/// Creates a flap setting from speeds in km/h.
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

/// Creates the flaps of the ASW 27 or the B.
///
/// The switch speeds are the lines in the diagram on page 5.9 at 320 kg. The
/// ranges of the settings 4 and 5 share one label in the diagram. The narrow range
/// with the lowest speeds is setting 5. The diagram does not show the settings A
/// and L. Setting A is for aerobatics.
const fn flaps(settings: &'static [FlapSetting]) -> Option<Flaps> {
    Some(Flaps::Settings {
        reference_mass: Some(kg(320.)),
        settings,
    })
}

const ASW_27: PresetConfiguration = PresetConfiguration {
    // Flight manual, pages 2.3 and 5.9. An ASW 27 with the option from TN 6 has the
    // settings of the B.
    flaps: flaps(&[
        setting("1", Some(160.), 285.),
        setting("2", Some(105.), 285.),
        setting("A", None, 215.),
        setting("3", Some(80.), 200.),
        setting("4", Some(73.), 180.),
        setting("5", Some(70.), 180.),
        setting("L", None, 150.),
    ]),
    // The standard water bags. TN 2, page 7.13 (capacity) and page 4.20 (dump time),
    // and TN 19, maintenance page 6.11 (arm).
    //
    // Bags of 140 L, together with a fuselage tank of 35 L, are an option. The newer
    // page 4.20 of TN 8 gives 240 s for 130 L.
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(100.),
        dump_time: Some(seconds(200)),
        arm: Some(mm(240.)),
    }]),
    ..BASE
};

const ASW_27_B: PresetConfiguration = PresetConfiguration {
    // TN 6, pages 2.3 and 5.9. The order of the settings comes from the placard on
    // maintenance page 9.6.
    flaps: flaps(&[
        setting("1", Some(170.), 285.),
        setting("2", Some(122.), 285.),
        setting("3a", Some(101.), 200.),
        setting("A", None, 215.),
        setting("3b", Some(80.), 200.),
        setting("4", Some(73.), 180.),
        setting("5", Some(70.), 180.),
        setting("L", None, 150.),
    ]),
    // - Wing: TN 8, page 7.13 (capacity) and page 4.20 (dump time), and TN 19,
    //   maintenance page 6.11 (arm of a full tank). The older page 4.20 of TN 2
    //   gives a dump time of 180 s.
    // - Tail: TN 7, maintenance page 1.6 (maximum mass of the water), page 4.30
    //   (dump time), and maintenance page 6.11 (arm). The tail tank is an option for
    //   new aircraft from serial number 27174, and some earlier aircraft have it. The
    //   scale on page 7.20 goes up to 4 L.
    //
    // A fuselage tank of 35 L is also an option. The pilot must not fill it together
    // with the tail tank (TN 8, page 4.18).
    water_tanks: Some(&[
        WaterTank {
            name: "Wing",
            capacity: liters(155.),
            dump_time: Some(seconds(270)),
            arm: Some(mm(212.)),
        },
        WaterTank {
            name: "Tail",
            capacity: liters(2.8),
            dump_time: Some(seconds(40)),
            arm: Some(mm(4280.)),
        },
    ]),
    ..BASE
};

/// The loading of the ASW 27 and the B. The arms come from TN 19, maintenance page
/// 6.11.
const LOADING: Preset = Preset {
    // The page with the arm of the pilot was not available.
    seats: Some(Seats::One { arm: None }),
    // The compartment in front of the spar
    baggage_arm: Some(mm(175.)),
    removable_equipment: &[
        // The bottle of 3 L. Flight manual, page 7.14, also permits two US sizes and a
        // bottle of 4 L, but gives no mass for them.
        Equipment {
            name: "Oxygen bottle",
            mass: kg(4.4),
            arm: Some(mm(210.)),
        },
        // The approximate mass of the optional battery. The compartment can also hold
        // a trim weight. The maximum is 6 kg.
        Equipment {
            name: "Fin battery",
            mass: kg(1.8),
            arm: Some(mm(4132.)),
        },
    ],
    // Flight manual, page 7.15 (number and mass of the plates)
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(6. * 1.11),
        piece_mass: Some(kg(1.11)),
        arm: Some(mm(-1730.)),
    }),
    // Flight manual, page 2.1
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "ASW 27",
    presets: &[
        Preset {
            id: "asw-27",
            name: "ASW 27",
            configurations: &[ASW_27],
            ..LOADING
        },
        Preset {
            id: "asw-27-b",
            name: "ASW 27 B",
            configurations: &[ASW_27_B],
            ..LOADING
        },
    ],
};
