use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "ASW 24 manual": Flight Manual ASW 24, March 1989, with technical notes 2 and 6,
//   August 1992
// - "B manual": Flight Manual ASW 24 B, June 1994
// - "TN 2", "TN 6", "TN 10", and "TN 13": Technical notes of Alexander Schleicher for
//   the ASW 24, with the manual pages that they change. "TN 2, maintenance page 6.11"
//   is the page 6.11 that TN 2 contains for the maintenance manual. The complete
//   maintenance manual was not available.
// - "E TN 4", "E TN 5", and "E TN 8": Technical notes for the ASW 24 E, with the
//   manual pages that they change. The complete manuals of the E were not available.
// - "Web page": ASW 24 / ASW 24 B, and ASW 24 E, Alexander Schleicher, retrieved on
//   2026-12-13. Both pages show the same polar.
// - "LBA 366": German type certificate data sheet 366 for the ASW 24, issue 3,
//   October 1992, and for the ASW 24 B, issue 1, December 1994
// - "LBA 859": German type certificate data sheet 859 for the ASW 24 E, issue 2,
//   October 1992
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// A page number without the name of a document is valid for the ASW 24 manual and the
// B manual.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The ASW 24 B has another fuselage (TN 10) and a changed leading edge of the outer
// wing (TN 8 of the ASW 24). The change is an option for the other variants. The B
// manual and the web page give the same performance for both wings.
//
// No source gives a maximum speed for the airbrakes.
//
// The ASW 24 TOP with a removable engine is not in the presets, because no source
// gives a polar with the engine.

/// The values that all variants share, with standard tips.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    name: Some("Standard tips"),
    // Page 1.4, and E TN 4, page 1.4
    wing_area: Some(m2(10.)),
    // DMSt, page 4
    dmst_index: Some(106.),
    // Page 2.6, and LBA 859, page 3
    max_takeoff_mass: Some(kg(500.)),
    // Page 6.5 (capacity of the standard water bags), page 4.17 (dump time), and TN 2 and
    // TN 10, maintenance page 6.11 (arm). Bags with 155 L are an option.
    //
    // The drawing that contains the installation of the water bags (TN 3 of the
    // ASW 24) is also valid for the wing of the E (E TN 5).
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(130.),
        dump_time: Some(seconds(340)),
        arm: Some(mm(258.)),
    }]),
    // Page 5.4. The E has the same wing.
    stall_speed: Some(StallSpeed {
        speed: kmh(65.),
        mass: Some(kg(320.)),
    }),
    // Page 2.5, and E TN 4, page 4.35
    min_approach_speed: Some(kmh(95.)),
    // Pages 2.3 and 2.4, and LBA 859, page 3
    max_winch_launch_speed: Some(kmh(140.)),
    max_aerotow_speed: Some(kmh(180.)),
    flaps: Some(Flaps::None),
    // Web page, for the wing loading of 31 kg/m². The manual contains another polar
    // (page 5.7). It is a calculation with data from preliminary comparison flights, and it
    // has about 7 to 11 % less sink between 130 and 170 km/h at the same mass.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.57)),
            (kmh(130.), mps(1.09)),
            (kmh(170.), mps(2.03)),
        ],
        kg(31. * 10.),
    ))
};

/// The limits that the ASW 24 and the B share.
const GLIDER: PresetConfiguration = PresetConfiguration {
    // Pages 2.3 and 2.4
    vra: Some(kmh(205.)),
    va: Some(kmh(205.)),
    max_landing_gear_speed: Some(kmh(205.)),
    // Page 4.18
    vne: Some(Vne {
        speed: kmh(280.),
        constant_up_to: Some(meters(3000.)),
        table: &[
            (meters(5000.), kmh(250.)),
            (meters(7000.), kmh(225.)),
            (meters(9000.), kmh(200.)),
            (meters(11000.), kmh(175.)),
            (meters(13000.), kmh(150.)),
        ],
    }),
    // Page 2.6
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(240.),
        aft: mm(370.),
    })),
    ..BASE
};

const ASW_24: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(463),
    // OLC
    olc_handicap: Some(107.),
    ..GLIDER
};

const ASW_24_B: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(464),
    // OLC
    olc_handicap: Some(108.),
    ..GLIDER
};

const ASW_24_E: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(465),
    // OLC
    olc_handicap: Some(107.),
    // LBA 859, page 3, also for the maximum takeoff mass in `BASE`. The limit for a
    // self-launch is 460 kg. The stall turn in E TN 4, page 4.44, uses a VA of 205 km/h.
    vra: Some(kmh(200.)),
    va: Some(kmh(200.)),
    max_landing_gear_speed: Some(kmh(200.)),
    // LBA 859, page 3. The manual page about high altitudes was not available.
    vne: Some(Vne {
        speed: kmh(280.),
        constant_up_to: None,
        table: &[],
    }),
    // LBA 859, page 4
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(270.),
        aft: mm(370.),
    })),
    ..BASE
};

/// Adds the winglets to a configuration with standard tips.
///
/// The winglets are 0.3 m high (TN 6 and E TN 4) or 0.5 m high (TN 13 and E TN 8).
/// The technical notes do not change the span, the wing area, the masses, the speed
/// limits, or the center of gravity limits. They give no polar or stall speed with
/// winglets, so these values are the ones of the standard tips.
///
/// The lists have no entry for the B with winglets, so it uses the one of the ASW 24.
const fn winglets(configuration: PresetConfiguration, weglide_id: u32) -> PresetConfiguration {
    PresetConfiguration {
        id: "winglets",
        name: Some("Winglets"),
        weglide_id: Some(weglide_id),
        // DMSt, page 4
        dmst_index: Some(107.),
        // OLC
        olc_handicap: Some(108.),
        ..configuration
    }
}

/// The loading of all variants. TN 2 and TN 10, maintenance page 6.11, if not stated
/// otherwise.
///
/// The E has the same datum (LBA 859, page 4) and the same length of the fuselage (E
/// TN 4, page 1.4). It also has the baggage compartment, the oxygen bottle, and the fin
/// battery (E TN 4, page 4.9 and maintenance page 6.3). The ASW 24 manual, page 7.6,
/// describes one difference of its cockpit: the fuel tank is in the place of the lower
/// baggage compartment.
///
/// The trim ballast is not in the presets, because the manuals give no maximum number
/// of plates. One plate has 3.05 kg in the ASW 24, with an arm of -1110 mm, and
/// 1.11 kg in the B, with an arm of -1680 mm (page 7.12, and maintenance page 6.11).
const LOADING: Preset = Preset {
    // TN 2 and TN 10, maintenance page 6.15, for a pilot of 85 kg with 2 kg of food. The
    // arm is -540 mm for 55 kg and -535 mm for 115 kg (maintenance page 6.9).
    seats: Some(Seats::One {
        arm: Some(mm(-538.)),
    }),
    // The ASW 24 also has a lower compartment with an arm of 200 mm.
    baggage_arm: Some(mm(175.)),
    removable_equipment: &[
        // The bottle of 3 L
        Equipment {
            name: "Oxygen bottle",
            mass: kg(4.4),
            arm: Some(mm(170.)),
        },
        // The approximate mass of the optional battery. The compartment can also hold a
        // trim weight. The maximum is 6 kg.
        Equipment {
            name: "Fin battery",
            mass: kg(1.8),
            arm: Some(mm(4190.)),
        },
    ],
    // The title page of the two manuals and of LBA 366
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "ASW 24",
    presets: &[
        Preset {
            id: "asw-24",
            name: "ASW 24",
            typical_empty_mass: Some(kg(230.)),
            configurations: &[ASW_24, winglets(ASW_24, 485)],
            ..LOADING
        },
        Preset {
            id: "asw-24-b",
            name: "ASW 24 B",
            typical_empty_mass: Some(kg(230.)),
            configurations: &[ASW_24_B, winglets(ASW_24_B, 485)],
            ..LOADING
        },
        Preset {
            id: "asw-24-e",
            name: "ASW 24 E",
            // Web page
            typical_empty_mass: Some(kg(275.)),
            // LBA 859, pages 2 and 3
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            // LBA 859, page 4, for the fuselage tank without the unusable fuel. Wing
            // tanks with 8.5 L, 2 x 8.5 L, or 15 L are an option.
            fuel: Some(Fuel {
                capacity: Some(liters(6.8 - 0.3)),
                consumption_per_hour: None,
                arm: None,
            }),
            configurations: &[ASW_24_E, winglets(ASW_24_E, 486)],
            ..LOADING
        },
    ],
};
