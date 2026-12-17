use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, FlapSetting, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
};

// Sources:
//
// - "L-13 manual": Pilot's Notes for the Blanik L-13 Sailplane, 2nd revised edition,
//   1967
// - "L-13 A manual": Letová příručka kluzáku L-13A, Do-L13A-1011-1, October 1981,
//   with changes up to January 1983, Czech edition
// - "L-13 AC manual": Sailplane Flight Manual L-13 AC Blanik, Do-L13AC.1013.3,
//   November 1998
// - "EASA.A.024": Type certificate data sheet EASA.A.024, issue 11, December 2022
// - "G24EU": FAA type certificate data sheet G24EU, revision 12, June 2022
// - "G60EU": FAA type certificate data sheet G60EU for the L-23, revision 9, July
//   2022
// - "BGA sheet": BGA glider data sheet Blanik (L-13), May 2023. The British Gliding
//   Association (BGA) made it from the manual Do-L13-1111.6, revision 2. The preset
//   uses it only for the landing gear speed, because no other available source gives
//   it.
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The L-13 and the L-13 A share one preset. The L-13 A has a stronger wing and a
// higher empty mass, but EASA.A.024, pages 4, 5, 13, and 14, gives the same
// dimensions, speeds, maximum mass, and center of gravity limits for both. The
// manual Do-L13-1111.6 for an L-13 with a reinforced wing (EASA.A.024, page 6) was
// not available.
//
// A configuration of the L-13 AC with the wing tip extensions for 16.2 m is missing.
// Its manual, Do-L13AC-1014.2, was not available, and no other source gives its polar.
// EASA.A.024, pages 8 and 9, lists only one built aircraft with this option.

/// The values that all variants share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // EASA.A.024, pages 5, 10, and 14. The limit of the L-13 and the L-13 A is 400 kg
        // for solo aerobatics (L-13 manual, page 17).
        max_takeoff_mass: Some(kg(500.)),
        // EASA.A.024, pages 4, 9, and 13, describes no water tanks.
        water_tanks: Some(&[]),
        // EASA.A.024, pages 5, 10, and 13
        max_winch_launch_speed: Some(kmh(120.)),
        ..PresetConfiguration::with_polar(polar)
    }
}

pub(crate) const FAMILY: Family = Family {
    name: "L-13 Blanik",
    presets: &[
        Preset {
            id: "l-13-blanik",
            name: "L-13 Blanik",
            alternative_names: &[
                "Blanik",
                "L-13",
                "L-13 A",
                "L-13 A Blanik",
                "L-13 Blaník",
                "Blanik L-13",
                "Blaník L-13",
                "Let L-13",
                "Let L-13 Blanik",
            ],
            // G24EU, page 1, which gives 1110, 2229, and 2880 mm behind the nose. Its
            // center of gravity limits show that the datum of EASA.A.024 is 2346 mm behind
            // the nose.
            seats: Some(Seats::Tandem {
                front_arm: Some(mm(1110. - 2346.)),
                rear_arm: Some(mm(2229. - 2346.)),
            }),
            baggage_arm: Some(mm(2880. - 2346.)),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(292.)),
            configurations: &[PresetConfiguration {
                id: "default",
                weglide_id: Some(549),
                // EASA.A.024, pages 4 and 13
                wing_area: Some(m2(19.15)),
                // DMSt, page 8
                dmst_index: Some(78.),
                // OLC
                olc_handicap: Some(78.),
                // L-13 A manual, page 3-1, with extended flaps. The speed is 60 km/h with
                // retracted flaps. The L-13 manual, page 16, gives the same speeds for 472 kg.
                stall_speed: Some(StallSpeed {
                    speed: kmh(55.),
                    mass: Some(kg(500.)),
                }),
                // L-13 A manual, page 2-20, for a normal approach with airbrakes and extended
                // flaps. This is the lower end of the range from 80 to 95 km/h. Without
                // airbrakes, the range is from 75 to 85 km/h.
                min_approach_speed: Some(kmh(80.)),
                // EASA.A.024, pages 5 and 13
                vra: Some(kmh(145.)),
                va: Some(kmh(145.)),
                max_aerotow_speed: Some(kmh(140.)),
                // BGA sheet
                max_landing_gear_speed: Some(kmh(240.)),
                // G24EU, page 1, which gives 136 kt for the airbrakes and for VNE. The
                // certificate and the manuals give this VNE as 253 km/h.
                max_airbrake_speed: Some(kmh(253.)),
                // EASA.A.024, pages 5 and 13. The table has steps: 245 km/h is the limit from
                // 2500 to 3000 m, and so on. The manuals give only the speed at low altitude.
                vne: Some(Vne {
                    speed: kmh(253.),
                    constant_up_to: Some(meters(2500.)),
                    table: const {
                        &[
                            (meters(3000.), kmh(245.)),
                            (meters(4000.), kmh(230.)),
                            (meters(5000.), kmh(215.)),
                            (meters(6000.), kmh(201.)),
                            (meters(7000.), kmh(187.)),
                            (meters(8000.), kmh(174.)),
                            (meters(9000.), kmh(161.)),
                            (meters(10000.), kmh(150.)),
                        ]
                    },
                }),
                // EASA.A.024, page 5, gives the angle and the maximum speed of the extended
                // flaps. The L-13 A manual, page 3-1, gives the same speed. The L-13 manual
                // permits partial flap, but the manuals name no positions and give no switch
                // speed.
                flaps: Some(Flaps::Settings {
                    reference_mass: None,
                    settings: const {
                        &[
                            FlapSetting {
                                name: "0",
                                switch_speed: None,
                                max_speed: Some(kmh(253.)),
                            },
                            FlapSetting {
                                name: "+8",
                                switch_speed: None,
                                max_speed: Some(kmh(110.)),
                            },
                        ]
                    },
                }),
                // EASA.A.024, pages 5 and 14
                center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                    CenterOfGravityRange {
                        forward: mm(112.),
                        aft: mm(300.),
                    },
                )),
                // L-13 A manual, page 5-2. The curve of the L-13 manual, page 23, has
                // about 30 % higher sink rates from 110 to 140 km/h. The preset uses the newer
                // curve, which is close to the curves of the L-23 and the L-13 AC.
                ..base(Polar::from_points(
                    [
                        (kmh(90.), mps(0.90)),
                        (kmh(130.), mps(1.75)),
                        (kmh(160.), mps(2.94)),
                    ],
                    kg(500.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "l-13-ac-blanik",
            name: "L-13 AC Blanik",
            alternative_names: &["L-13 AC", "Let L-13 AC", "Let L-13 AC Blanik"],
            // EASA.A.024, page 10
            typical_empty_mass: Some(kg(305.)),
            // G60EU, page 2, which gives -48.6 in, -6.7 in, and 21 in. The L-13 AC has the
            // cockpit of the L-23: the distance from the nose to the datum and the arms of the
            // instruments are almost the same (L-13 AC manual, pages 2-4 and 6-6). The minimum mass
            // of the pilot (L-13 AC manual, page 2-4) agrees with the front arm.
            seats: Some(Seats::Tandem {
                front_arm: Some(mm(-1234.)),
                rear_arm: Some(mm(-170.)),
            }),
            baggage_arm: Some(mm(533.)),
            // L-13 AC manual, page 2-4. The ballast is in a special front seat. The balance
            // chart uses the same arm for the front pilot and the ballast (L-13 AC manual,
            // page 6-4).
            trim_ballast: Some(TrimBallast {
                name: "Cockpit",
                max_mass: kg(15.),
                piece_mass: Some(kg(15.)),
                arm: Some(mm(-1234.)),
            }),
            engine: Some(Engine::None),
            // The DMSt list, the OLC list, and WeGlide do not have the L-13 AC. Their L-13 has
            // a larger span.
            configurations: &[PresetConfiguration {
                id: "default",
                name: Some("14.2 m"),
                // L-13 AC manual, page 1-4
                wing_area: Some(m2(17.44)),
                // L-13 AC manual, page 5-3
                stall_speed: Some(StallSpeed {
                    speed: kmh(67.),
                    mass: Some(kg(500.)),
                }),
                // L-13 AC manual, page 2-3
                min_approach_speed: Some(kmh(90.)),
                // L-13 AC manual, page 2-2
                vra: Some(kmh(160.)),
                va: Some(kmh(160.)),
                max_landing_gear_speed: Some(kmh(230.)),
                // L-13 AC manual, page 2-2. EASA.A.024, page 10, and G24EU, page 4, give 150
                // km/h.
                max_aerotow_speed: Some(kmh(140.)),
                // L-13 AC manual, page 4-15, which recommends the airbrakes at high speeds to
                // stay below VNE
                max_airbrake_speed: Some(kmh(230.)),
                // L-13 AC manual, pages 2-2 and 2-3, and EASA.A.024, pages 9 and 10, for 10000
                // m. The table in EASA.A.024 has steps: 223 km/h is the limit from 2500 to
                // 3000 m, and so on.
                vne: Some(Vne {
                    speed: kmh(230.),
                    constant_up_to: Some(meters(2500.)),
                    table: const {
                        &[
                            (meters(3000.), kmh(223.)),
                            (meters(4000.), kmh(209.)),
                            (meters(5000.), kmh(195.)),
                            (meters(6000.), kmh(182.)),
                            (meters(7000.), kmh(170.)),
                            (meters(8000.), kmh(158.)),
                            (meters(9000.), kmh(147.)),
                            (meters(10000.), kmh(136.)),
                        ]
                    },
                }),
                // The wing has only ailerons and airbrakes (L-13 AC manual, page 1-3).
                // EASA.A.024, page 9, mentions flaps, but it gives no speed or angle for them.
                flaps: Some(Flaps::None),
                // EASA.A.024, page 10
                center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                    CenterOfGravityRange {
                        forward: mm(143.),
                        aft: mm(337.),
                    },
                )),
                // L-13 AC manual, page 5-4
                ..base(Polar::from_points(
                    [
                        (kmh(90.), mps(0.91)),
                        (kmh(130.), mps(1.82)),
                        (kmh(170.), mps(3.84)),
                    ],
                    kg(500.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
