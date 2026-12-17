use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "Manual": Flight Manual SZD-55-1, issue IV, August 1991, revision 3, May 2012,
//   English edition
// - "BG-163/1": Polish type certificate data sheet BG-163/1, issue 4, March 2004
// - "LBA 401": German type certificate data sheet 401, issue 3, January 2004
// - "Brochure": SZD-55-1 Nexus, Allstar PZL Glider, 2020, English edition
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The datum of all arms is the leading edge of the wing at the root rib.
//
// One aircraft has lower limits than the preset. Serial number 551194072 has a
// maximum mass of 480 kg and 120 L of water in the wing (LBA 401, page 4).
//
// The SZD-55-1XM is not a separate preset, because the type certificate permits only
// one aircraft (BG-163/1, page 5). It has the same limits. A rib with a valve divides
// its wing tanks (BG-163/1, page 2).
//
// The Brochure mentions new winglets. They are not a separate configuration, because
// the DMSt list and WeGlide do not distinguish them and no source gives other values.
//
// The SZD-55-2 Nexus-e-motion with an electric motor is missing, because no flight
// manual, type certificate, or polar was available. It has other wing tips and
// larger ailerons than the SZD-55-1 (manufacturer's brochure of 2025).

pub(crate) const FAMILY: Family = Family {
    name: "SZD-55",
    presets: &[Preset {
        id: "szd-55",
        name: "SZD-55-1",
        alternative_names: &["SZD-55", "SZD-55-1 Nexus", "Nexus"],
        // Manual, page 17, which gives a formula. This is the arm for a pilot of 85 kg
        // with a parachute. The arm is -570 mm for 60 kg and -470 mm for 110 kg. Figure 3
        // on page 16 shows the pilot in front of the datum.
        seats: Some(Seats::One {
            arm: Some(mm(-520.)),
        }),
        // Manual, pages 16 and 17, for the compartment in front of the spar. The
        // compartment behind the spar has an arm of 500 mm.
        baggage_arm: Some(mm(190.)),
        // The aircraft needs a battery or a ballast of 2.2 kg in the fin. The empty mass
        // includes it (Manual, page 15a), so it is not removable equipment.
        removable_equipment: &[],
        // BG-163/1, page 1
        engine: Some(Engine::None),
        typical_empty_mass: Some(kg(215.)),
        configurations: &[PresetConfiguration {
            id: "default",
            weglide_id: Some(475),
            // Manual, page 9
            wing_area: Some(m2(9.6)),
            // DMSt, page 4
            dmst_index: Some(106.),
            // OLC
            olc_handicap: Some(106.),
            // Manual, page 14
            max_takeoff_mass: Some(kg(500.)),
            // Manual, page 33 (capacity of the wing tanks), page 38a (capacity of the tail
            // tank, and dump time), page 21 (arm of the full wing tanks), and page 16 (arm
            // of the tail tank). The manual gives 3.5 minutes for the wing tanks and says
            // only that the time for the tail tank is shorter. The Brochure gives 150 L for
            // the current aircraft, but no available manual or certificate has this limit.
            water_tanks: Some(&[
                WaterTank {
                    name: "Wing",
                    capacity: liters(195.),
                    dump_time: Some(seconds(210)),
                    arm: Some(mm(258.)),
                },
                WaterTank {
                    name: "Tail",
                    capacity: liters(9.6),
                    dump_time: Some(seconds(210)),
                    arm: Some(mm(3900.)),
                },
            ]),
            flaps: Some(Flaps::None),
            // Manual, page 43a. It is 84 km/h for 500 kg.
            stall_speed: Some(StallSpeed {
                speed: kmh(63.),
                mass: Some(kg(265.)),
            }),
            // Manual, page 45, for a light pilot without water. It is 105 km/h for a heavy
            // pilot with water.
            min_approach_speed: Some(kmh(90.)),
            // Manual, page 23. BG-163/1, page 3, gives 250 km/h as equivalent airspeed for
            // the VNE, the landing gear, and the airbrakes.
            vra: Some(kmh(195.)),
            va: Some(kmh(195.)),
            max_winch_launch_speed: Some(kmh(145.)),
            max_aerotow_speed: Some(kmh(155.)),
            max_landing_gear_speed: Some(kmh(255.)),
            max_airbrake_speed: Some(kmh(255.)),
            // Manual, pages 23 and 26. The calculation repeats the table in kilometers up to
            // 12000 m. The table in feet on the same page has lower speeds above 20000 ft and
            // contradicts the table in kilometers.
            vne: Some(Vne {
                speed: kmh(255.),
                constant_up_to: Some(meters(2000.)),
                table: &[],
            }),
            // Manual, page 14
            center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                CenterOfGravityRange {
                    forward: mm(283.),
                    aft: mm(441.),
                },
            )),
            // Manual, page 27, for a wing loading of 32.29 kg/m². The diagram also gives
            // 310 kg as the mass without water.
            ..PresetConfiguration::with_polar(Polar::from_points(
                [
                    (kmh(90.), mps(0.58)),
                    (kmh(130.), mps(1.04)),
                    (kmh(170.), mps(2.11)),
                ],
                kg(310.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
