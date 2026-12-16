use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, Flaps, Fuel, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne,
};

// Sources:
//
// - "A manual": Flight Manual Carat A, document FM3, November 2002, revision 1,
//   June 2004, English edition
// - "A maintenance manual": Maintenance Manual Carat A, November 2002, revision 1,
//   June 2004, English edition
// - "Maintenance manual": Wartungshandbuch Carat, document WHB2, March 1999. The
//   certified edition of November 1999 and the flight manual of the Carat were not
//   available.
// - "Motor web page": Technoflug web page "Der Motor" for the Carat, archived in
//   April 2001
// - "EASA.A.296": Type certificate data sheet EASA.A.296, issue 01, April 2023, for
//   the Carat
// - "LBA 880": German data sheet 880, issue 1, April 2001, for the Carat
// - "EASA.A.448": Type certificate data sheet EASA.A.448, issue 04, April 2015, for
//   the Carat A
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// The datum of all sources is the leading edge of the wing at the root rib, with the
// canopy frame horizontal.
//
// Optional winglets have no configuration, because the DMSt list, the OLC list, and
// WeGlide do not distinguish them.

/// The values that both variants share. They have the same wing and the same speed
/// limits.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    weglide_id: Some(174),
    // EASA.A.296, page 5, and A manual, page 1.5
    wing_area: Some(m2(10.58)),
    // DMSt, page 5
    dmst_index: Some(93.),
    // OLC
    olc_handicap: Some(93.),
    // A manual, page 7.8. EASA.A.296, pages 5 and 6, describes no water tanks.
    water_tanks: Some(&[]),
    // A manual, page 2.3. No source gives another speed for the Carat.
    min_approach_speed: Some(kmh(110.)),
    // EASA.A.296, page 6, and A manual, page 2.2. The maximum speeds for a winch
    // launch and an aerotow are missing, because the aircraft can only launch with its
    // engine (EASA.A.296, page 6, and A manual, page 2.6).
    vra: Some(kmh(185.)),
    va: Some(kmh(185.)),
    max_landing_gear_speed: Some(kmh(130.)),
    // LBA 880, page 3, and EASA.A.448, page A-3
    max_airbrake_speed: Some(kmh(250.)),
    // Maintenance manual, page 7.2, and A manual, page 4.15
    vne: Some(Vne {
        speed: kmh(250.),
        constant_up_to: Some(meters(5000.)),
        table: &[],
    }),
    flaps: Some(Flaps::None),
    // EASA.A.296, page 6, and A manual, page 2.4
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(260.),
        aft: mm(400.),
    })),
    // A manual, page 5.8. The best glide ratio in the text is 35, but the curve gives
    // only about 33.5. The maintenance manual of the Carat, page 1.5, has no curve. It
    // gives a best glide ratio of 34 and the same minimum sink rate of 0.75 m/s at
    // 85 km/h.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.76)),
            (kmh(130.), mps(1.23)),
            (kmh(170.), mps(2.39)),
        ],
        kg(470.),
    ))
};

/// Maintenance manual, page 6.4, and A maintenance manual, page 6.4
const FUEL_ARM: f64 = -332.;

/// Maintenance manual, page 6.4, and A maintenance manual, page 6.4
const BAGGAGE_ARM: f64 = 1160.;

pub(crate) const FAMILY: Family = Family {
    name: "Carat",
    presets: &[
        Preset {
            id: "carat",
            name: "Carat",
            // Maintenance manual, page 6.4, for a large pilot. It is 425 mm for a small
            // pilot.
            seats: Some(Seats::One {
                arm: Some(mm(535.)),
            }),
            baggage_arm: Some(mm(BAGGAGE_ARM)),
            // Maintenance manual, page 1.3
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // EASA.A.296, page 5: total minus unusable fuel
                capacity: Some(liters(45. - 1.)),
                // Motor web page, at 200 km/h
                consumption_per_hour: Some(liters(10.8)),
                arm: Some(mm(FUEL_ARM)),
            }),
            typical_empty_mass: Some(kg(341.)),
            configurations: &[PresetConfiguration {
                // EASA.A.296, page 6
                max_takeoff_mass: Some(kg(470.)),
                // Maintenance manual, page 1.5
                stall_speed: Some(StallSpeed {
                    speed: kmh(80.),
                    mass: Some(kg(470.)),
                }),
                ..BASE
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "carat-a",
            name: "Carat A",
            // A maintenance manual, page 6.4, for a large pilot and the aft limit. It is
            // 425 mm for a small pilot.
            seats: Some(Seats::One {
                arm: Some(mm(525.)),
            }),
            baggage_arm: Some(mm(BAGGAGE_ARM)),
            // A manual, page 1.3
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // A manual, page 2.4: usable fuel
                capacity: Some(liters(52.)),
                // A manual, page 5.6, in level flight at 200 km/h and 3000 rpm. It is
                // 14.8 L/h in a climb at the same engine speed.
                consumption_per_hour: Some(liters(12.2)),
                arm: Some(mm(FUEL_ARM)),
            }),
            typical_empty_mass: Some(kg(341.)),
            configurations: &[PresetConfiguration {
                // A manual, page 2.4. The limit is 470 kg for an aircraft without service
                // bulletin SB 01 of June 2004 (EASA.A.448, pages A-3 and A-4).
                max_takeoff_mass: Some(kg(490.)),
                // A manual, page 5.3, without engine power and with a retracted landing
                // gear. It is 79 km/h with an extended landing gear. Page 1.5 gives the
                // same 77 km/h for 470 kg, the maximum mass before SB 01.
                stall_speed: Some(StallSpeed {
                    speed: kmh(77.),
                    mass: Some(kg(490.)),
                }),
                ..BASE
            }],
            ..Preset::EMPTY
        },
    ],
};
