use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, Flaps, Fuel, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
};

// Sources:
//
// - "ASK 21 manual": Flight Manual ASK 21, April 1980, with the amendments up to
//   technical note 29, and page 10b of technical note 35, March 2012
// - "ASK 21 TN 4b": the appendix of the ASK 21 manual from technical note 4b,
//   December 2012
// - "Mi manual": Flight Manual ASK 21 Mi, December 2007
// - "Mi TN 1": the pages of the Mi manual from technical note 1, January 2008
// - "Mi TN 21": the pages of the Mi manual from technical note 21, September
//   2022. The technical note is for the registration in the USA, but its
//   limitations are the same as in the Mi manual. The presets use its newer polar
//   and its arms.
// - "B manual": Flight Manual ASK 21 B, English issue of 23 November 2018
// - "B TN 9": the pages of the B manual from technical note 9, May 2022
// - "ASK 21 maintenance manual": Maintenance Manual ASK 21, April 1980, page 33
//   of technical note 35, March 2012
// - "B maintenance manual": Maintenance Manual ASK 21 B, June 2018
// - "EASA.A.221": Type certificate data sheet EASA.A.221, issue 06, July 2024
// - "Mi web page": technical data of the ASK 21 Mi, Alexander Schleicher, archived on
//   2006-10-08
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The datum of all sources is the leading edge of the wing at the root rib.

/// The values that all variants share.
///
/// The landing gear is fixed, so it has no maximum speed.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        // ASK 21 manual, page 5, Mi manual, page 1.4, and B manual, page 1.4
        wing_area: Some(m2(17.95)),
        // DMSt, page 8
        dmst_index: Some(92.),
        // EASA.A.221, pages 4, 8, and 12, describes no water tanks and no flaps.
        water_tanks: Some(&[]),
        flaps: Some(Flaps::None),
        // ASK 21 manual, page 8, Mi manual, page 2.3, and B manual, pages 2.2 and
        // 2.3
        va: Some(kmh(180.)),
        max_winch_launch_speed: Some(kmh(150.)),
        max_aerotow_speed: Some(kmh(180.)),
        // ASK 21 manual, page 8, Mi manual, page 4.27, and B manual, page 2.10. The
        // tables of the Mi and the B have steps: 267 km/h is the limit above 2000 m
        // and below 3000 m, and so on.
        // Aircraft for the Netherlands according to technical note 1 have 260 km/h,
        // and 248, 237, 222, and 210 km/h at the altitudes of the table.
        vne: Some(Vne {
            speed: kmh(280.),
            constant_up_to: Some(meters(2000.)),
            table: const {
                &[
                    (meters(3000.), kmh(267.)),
                    (meters(4000.), kmh(255.)),
                    (meters(5000.), kmh(239.)),
                    (meters(6000.), kmh(226.)),
                ]
            },
        }),
        // Mi manual, page 2.9, as the speed for the load factors with extended
        // airbrakes, and B manual, page 4.21, which permits the airbrakes in the
        // yellow range. The ASK 21 manual gives no limit, but the ASK 21 has the
        // same airbrakes.
        max_airbrake_speed: Some(kmh(280.)),
        // ASK 21 manual, page 10, Mi manual, page 2.8, and B manual, page 2.4
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(234.),
            aft: mm(469.),
        })),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The values that the ASK 21 and the B share.
const fn glider(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // ASK 21 manual, page 9, and B manual, page 2.4. The limit of serial number
        // 21001 is 570 kg (EASA.A.221, page 5).
        max_takeoff_mass: Some(kg(600.)),
        // ASK 21 manual, page 26, and B manual, page 5.4
        stall_speed: Some(StallSpeed {
            speed: kmh(74.),
            mass: Some(kg(600.)),
        }),
        // ASK 21 manual, page 9, and B manual, page 2.3
        min_approach_speed: Some(kmh(90.)),
        // ASK 21 manual, page 8, and B manual, page 2.2
        vra: Some(kmh(200.)),
        ..base(polar)
    }
}

/// The polar curve for 600 kg. B manual, page 5.6, and Mi TN 21, page 5.11, show
/// the same curve.
const POLAR_600KG: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.77)),
        (kmh(130.), mps(1.28)),
        (kmh(170.), mps(2.45)),
    ],
    kg(600.),
);

/// The loading that all variants share.
const LOADING: Preset = Preset {
    // ASK 21 maintenance manual, page 33, Mi TN 21, page 6.4, and B maintenance
    // manual, page 6.10
    baggage_arm: Some(mm(250.)),
    ..Preset::EMPTY
};

/// The loading that the ASK 21 and the B share.
const GLIDER_LOADING: Preset = Preset {
    // B TN 9, page 7.14, and B maintenance manual, page 6.10. The ASK 21 manual,
    // page 10b, permits the same number of plates with the same effect on the
    // minimum load, but it does not give their mass and their arm. An optional
    // holder in the fin takes 12 kg of ballast for spin training (ASK 21 TN 4b,
    // page 4 of 5, and B manual, page 2.4).
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(12.),
        piece_mass: Some(kg(1.)),
        arm: Some(mm(-1640.)),
    }),
    engine: Some(Engine::None),
    ..LOADING
};

pub(crate) const FAMILY: Family = Family {
    name: "ASK 21",
    presets: &[
        Preset {
            id: "ask-21",
            name: "ASK 21",
            alternative_names: &["K 21"],
            // ASK 21 maintenance manual, page 33. The front arm is the value for the
            // aft limit. It is -1250 mm for the forward limit. The page gives only one
            // rear arm.
            seats: Some(Seats::Tandem {
                front_arm: Some(mm(-1185.)),
                rear_arm: Some(mm(-80.)),
            }),
            typical_empty_mass: Some(kg(360.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(292),
                // OLC
                olc_handicap: Some(92.),
                // ASK 21 manual, page 40
                ..glider(Polar::from_points(
                    [
                        (kmh(90.), mps(0.755)),
                        (kmh(130.), mps(1.3)),
                        (kmh(170.), mps(2.53)),
                    ],
                    kg(570.),
                ))
            }],
            ..GLIDER_LOADING
        },
        Preset {
            id: "ask-21-mi",
            name: "ASK 21 Mi",
            // Mi web page. The current page gives 360 kg, which is the mass of the ASK
            // 21.
            typical_empty_mass: Some(kg(495.)),
            // Mi TN 21, page 6.5. The values for the aft limit. The arms are from
            // -1250 to -1185 mm (front) and from -80 to -77 mm (rear), and the manual
            // requires the less favorable value.
            seats: Some(Seats::Tandem {
                front_arm: Some(mm(-1185.)),
                rear_arm: Some(mm(-77.)),
            }),
            // Mi TN 1, page 7.28, for the additional holder at the nose bulkhead. No
            // available source gives its arm. The original holder beside the nose tow
            // release takes plates of 3 kg with an arm of -1640 mm (Mi TN 21, page 6.4).
            // It is not in the preset, because no available source gives its maximum
            // mass. A third holder in the fin takes 12 plates of 1 kg for spin training
            // (Mi manual, page 9.A.3). All holders are options.
            trim_ballast: Some(TrimBallast {
                name: "Nose",
                max_mass: kg(12.),
                piece_mass: Some(kg(1.)),
                arm: None,
            }),
            // Mi manual, page 1.4
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // Mi manual, page 2.11: total minus unusable fuel
                capacity: Some(liters(23.2 - 0.2)),
                // Mi manual, page 5.9, in level flight. It is 16 to 17 L/h in a climb
                // (page 5.8).
                consumption_per_hour: Some(liters(14.)),
                // Mi TN 21, page 6.4
                arm: Some(mm(900.)),
            }),
            configurations: &[PresetConfiguration {
                weglide_id: Some(294),
                // OLC
                olc_handicap: Some(92.),
                // Mi manual, page 2.8. The limit is 600 kg after the removal of the
                // engine (page 9.B.2).
                max_takeoff_mass: Some(kg(705.)),
                // Mi manual, page 5.4
                stall_speed: Some(StallSpeed {
                    speed: kmh(76.),
                    mass: Some(kg(625.)),
                }),
                // Mi manual, page 2.5
                min_approach_speed: Some(kmh(98.)),
                // Mi manual, page 2.2
                vra: Some(kmh(180.)),
                // The Mi manual, page 5.11, has an older polar of the ASK 21 for 563 kg.
                ..base(POLAR_600KG)
            }],
            ..LOADING
        },
        Preset {
            id: "ask-21-b",
            name: "ASK 21 B",
            alternative_names: &["K 21 B"],
            // B maintenance manual, page 6.9. The values for the aft limit. The arms
            // are from -1240 to -1140 mm (front) and from -90 to -30 mm (rear), and the
            // manual requires the less favorable value.
            seats: Some(Seats::Tandem {
                front_arm: Some(mm(-1140.)),
                rear_arm: Some(mm(-30.)),
            }),
            typical_empty_mass: Some(kg(360.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(293),
                // The OLC list has no entry for the B.
                olc_handicap: None,
                ..glider(POLAR_600KG)
            }],
            ..GLIDER_LOADING
        },
    ],
};
