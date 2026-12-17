use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
    WaterTank,
};

// Sources:
//
// - "S manual": Flight Manual Glasflügel 304 S, document G304S/AFM, August 2014.
//   Revision 2 of May 2022 was not available.
// - "MS manual": Flight Manual Glasflügel 304 MS, document G304MS/AFM, July 2014.
//   Revision 1 for the steerable tail wheel (service bulletin G304MS-07) was not
//   available.
// - "eS supplement": Flight Manual Supplement Glasflügel 304 eS, document
//   G304eS/AFMSupp, September 2016, revision 1, November 2017. Revision 2 for the
//   GEN4 batteries (G304eS-13) was not available.
// - "Jet supplement": Flight Manual Supplement Glasflügel 304 S Jet, document
//   G304SJet/AFMSupp, revision 1, December 2023. Only the revised pages were
//   available.
// - "EASA.A.030": Type certificate data sheet EASA.A.030, issue 08, May 2025
// - "Brochure": Shark, HpH Sailplanes, March 2025
// - "G304eS-13": Service bulletin G304eS-13 b, November 2024
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The two supplements belong to the S manual. The SJ and the eS therefore use the S
// manual for all values that the available pages of the supplements do not change.
//
// The manuals do not give the arm of the baggage. The S can have a water tank in the
// fuselage (EASA.A.030, page 17), but no source gives its capacity.
//
// The OLC list also has a configuration with 15 m. It has no preset configuration,
// because no source gives a polar for this span. The Shark RES has no preset,
// because it is not on the type certificate and no manual was available.

/// The polar curve for 370 kg. S manual, page 5-3, and MS manual, page 5-4,
/// contain the same diagram. The curve ends at 150 km/h.
///
/// The brochure has almost the same curve, but for 395 kg. The curve for
/// 600 kg in the manuals agrees better with 370 kg.
///
/// The propeller blades of the eS reduce the glide ratio by about 1 point (eS
/// supplement, page 5-2). The curve does not contain this difference.
const POLAR: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.5)),
        (kmh(120.), mps(0.75)),
        (kmh(150.), mps(1.21)),
    ],
    kg(370.),
);

/// The values that all variants share.
///
/// Aircraft with a serial number that ends in "-S" have lower limits than the newer
/// aircraft with "-MS". The presets have the limits of the newer aircraft. The older
/// aircraft have 180 km/h for V<sub>A</sub> and V<sub>RA</sub>, and 150 km/h with
/// flap L (S manual, page 9-1). An SJ or an eS of this type also has a maximum
/// takeoff mass of 571 kg (EASA.A.030, pages 26 and 31).
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    // S manual and MS manual, page 1-5
    wing_area: Some(m2(11.8)),
    // DMSt, page 2
    dmst_index: Some(119.),
    // OLC
    olc_handicap: Some(118.),
    // S manual, page 2-3, and MS manual, page 2-6
    max_takeoff_mass: Some(kg(600.)),
    water_tanks: Some(WATER_TANKS),
    // S manual and MS manual, page 5-2, flap L
    stall_speed: Some(StallSpeed {
        speed: kmh(65.),
        mass: Some(kg(420.)),
    }),
    // S manual, page 2-3, and MS manual, page 2-4
    min_approach_speed: Some(kmh(94.)),
    // S manual, page 2-1, and MS manual, page 2-2
    vra: Some(kmh(200.)),
    va: Some(kmh(200.)),
    max_winch_launch_speed: Some(kmh(130.)),
    max_aerotow_speed: Some(kmh(150.)),
    // S manual, page 2-2, and MS manual, page 2-3
    vne: Some(Vne {
        speed: kmh(260.),
        constant_up_to: Some(meters(4000.)),
        table: &[
            (meters(5000.), kmh(248.)),
            (meters(6000.), kmh(234.)),
            (meters(7000.), kmh(221.)),
            (meters(8000.), kmh(209.)),
            (meters(9000.), kmh(197.)),
            (meters(10000.), kmh(185.)),
        ],
    }),
    // S manual, page 2-10, and MS manual, page 2-2
    max_landing_gear_speed: Some(kmh(180.)),
    // S manual, page 4-13, and MS manual, page 4-15
    max_airbrake_speed: Some(kmh(260.)),
    flaps: Some(Flaps::Settings {
        reference_mass: None,
        settings: &flap_settings(110.),
    }),
    // S manual, page 2-4, and MS manual, page 2-7. The eS supplement, page 6-2, gives
    // an aft limit of 378 mm, but page 2-5 says that the limits do not change.
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(251.),
        aft: mm(387.),
    })),
    ..PresetConfiguration::with_polar(POLAR)
};

/// The flap settings. The manuals do not give a mass for the switch speeds.
///
/// - Maximum speeds: S manual, page 2-1, and MS manual, page 2-2. The manuals give no
///   separate limit for the settings 0, -1, and -2, so V<sub>NE</sub> is the limit
///   (EASA.A.030, page 18).
/// - Switch speeds: S manual, page 7-2, and MS manual, page 7-3. Only the speed for
///   setting -1 differs.
const fn flap_settings(minus_1: f64) -> [FlapSetting; 6] {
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

    [
        setting("-2", Some(160.), 260.),
        setting("-1", Some(minus_1), 260.),
        setting("0", Some(95.), 260.),
        setting("+1", None, 200.),
        setting("+2", None, 200.),
        setting("L", None, 160.),
    ]
}

/// - Capacities and arms: S manual and MS manual, pages 6-3 to 6-5
/// - Dump times: S manual, pages 4-11 and 4-12, and MS manual, pages 4-23 and 4-24
const WATER_TANKS: &[WaterTank] = &[
    WaterTank {
        name: "Wing",
        capacity: liters(194.),
        dump_time: Some(seconds(240)),
        arm: Some(mm(225.)),
    },
    WaterTank {
        name: "Tail",
        capacity: liters(6.),
        dump_time: Some(seconds(180)),
        arm: Some(mm(4215.)),
    },
    // The standard capacity. The maximum capacity is 4.5 L.
    WaterTank {
        name: "Trim",
        capacity: liters(4.),
        dump_time: None,
        arm: Some(mm(4215.)),
    },
];

/// The loading that all variants share.
const LOADING: Preset = Preset {
    // eS supplement, page 6-3, as a part of a formula. The S manual and the MS
    // manual do not give an arm. They have the same cockpit, the same cockpit load,
    // and the same factors for the trim ballast (S manual, page 2-4, and MS manual,
    // page 2-7).
    seats: Some(Seats::One {
        arm: Some(mm(-430.)),
    }),
    // S manual, page 2-4, and MS manual, page 2-7. The manuals give neither the mass
    // of one plate nor the arm.
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(12.),
        piece_mass: None,
        arm: None,
    }),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "HpH 304 Shark",
    presets: &[
        Preset {
            id: "hph-304-s",
            name: "HpH 304 S",
            alternative_names: &["Glasflügel 304 S", "Glasfluegel 304 S", "HpH 304 S Shark"],
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(310.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(82),
                ..BASE
            }],
            ..LOADING
        },
        Preset {
            id: "hph-304-sj",
            name: "HpH 304 SJ",
            alternative_names: &[
                "Glasflügel 304 S Jet",
                "HpH 304 S Jet",
                "HpH 304 SJ Shark",
                "HpH 304 Shark Jet",
                "Shark 304 SJ",
            ],
            // EASA.A.030, page 29
            engine: Some(Engine::Sustainer(Drive::Jet)),
            fuel: Some(Fuel {
                // EASA.A.030, page 30, which does not give the unusable fuel
                capacity: Some(liters(33.)),
                consumption_per_hour: None,
                // Jet supplement, page 2-3
                arm: Some(mm(537.)),
            }),
            typical_empty_mass: Some(kg(365.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(83),
                ..BASE
            }],
            ..LOADING
        },
        Preset {
            id: "hph-304-ms",
            name: "HpH 304 MS",
            alternative_names: &[
                "Glasflügel 304 MS",
                "HpH 304 MS Shark",
                "HpH 304 Shark MS",
                "Shark 304 MS",
            ],
            // EASA.A.030, page 20
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // MS manual, page 5-5: usable fuel of the fuselage tank. EASA.A.030,
                // page 21, gives 13.5 L with 1.5 L of unusable fuel. Two optional wing
                // tanks have 11 L each and an arm of 225 mm (MS manual, page 6-6).
                capacity: Some(liters(13.)),
                // MS manual, page 5-5, in level flight. It is 21.5 L/h in a climb.
                consumption_per_hour: Some(liters(17.)),
                // MS manual, page 6-6
                arm: Some(mm(535.)),
            }),
            typical_empty_mass: Some(kg(375.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(81),
                flaps: Some(Flaps::Settings {
                    reference_mass: None,
                    settings: &flap_settings(130.),
                }),
                ..BASE
            }],
            ..LOADING
        },
        Preset {
            id: "hph-304-es",
            name: "HpH 304 eS",
            alternative_names: &[
                "Glasflügel 304 eS",
                "HpH 304 eS Shark",
                "HpH 304 Shark eS",
                "HpH 304 Shark FES",
                "HpH Shark 304 eS",
                "Shark 304 eS",
            ],
            // eS supplement, page 6-3: mass and moment of both GEN2 batteries in a
            // formula. Page 7-8 gives 15.5 kg for each GEN2 battery. The GEN4
            // batteries are 1.27 kg heavier (G304eS-13).
            propulsion_equipment: &[Equipment {
                name: "FES batteries",
                mass: kg(32.),
                arm: Some(mm(32320. / 32.)),
            }],
            // EASA.A.030, page 24
            engine: Some(Engine::Sustainer(Drive::Electric)),
            typical_empty_mass: Some(kg(365.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(80),
                ..BASE
            }],
            ..LOADING
        },
    ],
};
