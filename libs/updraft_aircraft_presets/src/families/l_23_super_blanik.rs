use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
};

// Sources:
//
// - "Manual": Sailplane Flight Manual L 23 Super-Blanik, Do-L23.1014.5, January
//   2002, revision 1, April 2002, for serial numbers from 029005
// - "1993 manual": Sailplane Flight Manual L 23 Super-Blanik, Do-L23.1012.5,
//   December 1993, with changed pages up to January 1999, for serial numbers from
//   938101
// - "EASA.A.044": Type certificate data sheet EASA.A.044, issue 08, September 2019
// - "G60EU": FAA type certificate data sheet G60EU, revision 9, July 2022
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib,
// 2376.5 mm behind the nose.
//
// The manual gives the speeds in km/h and in knots. The preset uses the values in
// km/h. The 1993 manual gives them only in knots.

/// The values that both spans share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // EASA.A.044, page 5. This is the limit up to serial number 029004, and it is
        // 530 kg from 029005. The preset uses the lower limit, because the serial
        // numbers show that most production series have it.
        max_takeoff_mass: Some(kg(510.)),
        // EASA.A.044, page 4, describes no water tanks and no flaps.
        water_tanks: Some(&[]),
        flaps: Some(Flaps::None),
        // Manual, page 2-3. The 1993 manual, page 2-3, gives 41 kt (76 km/h).
        min_approach_speed: Some(kmh(90.)),
        // Manual, page 2-2, and EASA.A.044, page 5. The limit up to serial number 938030
        // is 160 km/h (EASA.A.044, page 5). The 1993 manual, page 2-2, gives 86 kt
        // (159 km/h) also for later aircraft, but the certificate does not.
        vra: Some(kmh(150.)),
        // Manual, page 2-2, and EASA.A.044, page 5
        va: Some(kmh(150.)),
        max_winch_launch_speed: Some(kmh(120.)),
        max_aerotow_speed: Some(kmh(150.)),
        max_landing_gear_speed: Some(kmh(230.)),
        // Manual, page 4-14, which recommends the airbrakes at high speeds to stay below
        // VNE
        max_airbrake_speed: Some(kmh(230.)),
        // Manual, page 2-5
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(112.),
            aft: mm(325.),
        })),
        ..PresetConfiguration::with_polar(polar)
    }
}

pub(crate) const FAMILY: Family = Family {
    name: "L-23 Super Blanik",
    presets: &[Preset {
        id: "l-23-super-blanik",
        name: "L-23 Super Blanik",
        alternative_names: &[
            "L-23",
            "Let L-23",
            "Let L-23 Super Blanik",
            "Blanik L-23",
            "Super Blanik",
        ],
        // G60EU, page 2, which gives -48.6 in and -6.7 in. The scales of the balance
        // chart give about the same ratio (manual, page 6-4).
        seats: Some(Seats::Tandem {
            front_arm: Some(mm(-1234.)),
            rear_arm: Some(mm(-170.)),
        }),
        // G60EU, page 2, which gives 21 in. The manual, page 6-3, ignores the small
        // effect of the baggage on the center of gravity.
        baggage_arm: Some(mm(533.)),
        // Manual, page 2-4. The ballast is in a special front seat. The balance chart
        // uses the same arm for the front pilot and the ballast (manual, page 6-3).
        trim_ballast: Some(TrimBallast {
            name: "Cockpit",
            max_mass: kg(15.),
            piece_mass: Some(kg(15.)),
            arm: Some(mm(-1234.)),
        }),
        engine: Some(Engine::None),
        typical_empty_mass: Some(kg(310.)),
        configurations: &[
            PresetConfiguration {
                id: "default",
                name: Some("16.2 m"),
                weglide_id: Some(573),
                // Manual, page 1-3
                wing_area: Some(m2(19.15)),
                // DMSt, page 8
                dmst_index: Some(78.),
                // OLC
                olc_handicap: Some(78.),
                // Manual, page 5-3
                stall_speed: Some(StallSpeed {
                    speed: kmh(60.),
                    mass: Some(kg(510.)),
                }),
                // Manual, pages 2-2 and 2-3. The table has steps: 215 km/h is the limit
                // above 6000 m and below 7500 m, and so on (G60EU, page 1). G60EU gives
                // the lower speeds of the wing tip extensions for both spans. VNE up to
                // serial number 938030 is 250 km/h (EASA.A.044, page 5) below 4200 m, and
                // the speeds of this table apply above it (G60EU, page 1).
                vne: Some(Vne {
                    speed: kmh(230.),
                    constant_up_to: Some(meters(6000.)),
                    table: &[
                        (meters(7500.), kmh(215.)),
                        (meters(9000.), kmh(200.)),
                        (meters(10500.), kmh(185.)),
                    ],
                }),
                // Manual, page 5-5, for the higher maximum mass of the newer aircraft
                ..base(Polar::from_points(
                    [
                        (kmh(90.), mps(0.92)),
                        (kmh(130.), mps(1.78)),
                        (kmh(170.), mps(3.66)),
                    ],
                    kg(530.),
                ))
            },
            // The wing tip extensions are approved from serial number 938101 (EASA.A.044,
            // page 4).
            PresetConfiguration {
                id: "18-2m",
                name: Some("18.2 m"),
                weglide_id: Some(304),
                // Manual, page 1-3
                wing_area: Some(m2(20.)),
                // DMSt, page 8
                dmst_index: Some(80.),
                // OLC
                olc_handicap: Some(80.),
                // Manual, page 5-3
                stall_speed: Some(StallSpeed {
                    speed: kmh(54.),
                    mass: Some(kg(510.)),
                }),
                // Manual, pages 2-2 and 2-3. The table has steps: 210 km/h is the limit
                // above 4200 m and below 6000 m, and so on (G60EU, page 1).
                vne: Some(Vne {
                    speed: kmh(230.),
                    constant_up_to: Some(meters(4200.)),
                    table: &[
                        (meters(6000.), kmh(210.)),
                        (meters(7500.), kmh(195.)),
                        (meters(9000.), kmh(180.)),
                        (meters(10500.), kmh(165.)),
                    ],
                }),
                // Manual, page 5-5, for the higher maximum mass of the newer aircraft
                ..base(Polar::from_points(
                    [
                        (kmh(90.), mps(0.85)),
                        (kmh(130.), mps(1.76)),
                        (kmh(170.), mps(3.70)),
                    ],
                    kg(530.),
                ))
            },
        ],
        ..Preset::EMPTY
    }],
};
