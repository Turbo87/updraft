use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "Manual": Flight Manual STEMME S10, Variant S12, August 2016, amendment 5,
//   June 2023, English EASA edition
// - "Maintenance manual": Maintenance Manual STEMME S10, Variant S12, July 2023,
//   amendment 6, January 2026
// - "EASA.A.054": Type certificate data sheet EASA.A.054, issue 08, December 2025
// - "G06CE": FAA type certificate data sheet G06CE, revision 6, March 2025
// - "First manual": the Manual without amendments, August 2016
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-16, which has no page numbers
//
// The datum of both manuals and both data sheets is the leading edge of the inner
// wing, with a wedge of 1000:54 on the tail boom horizontal. The S10 has a wedge of
// 1000:84, so its arms are not valid for the S12.
//
// The S12 can also have short wing tips with 21.4 m or short winglets with 21.7 m,
// for example as the S12-SW (EASA.A.054, page 19). They have no configuration,
// because their flight manual supplements also have only the polar of the S10. The
// exception for the 25 m wing does not extend to them.

const fn flap(name: &'static str, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        // The manual recommends no speed ranges.
        switch_speed: None,
        max_speed: Some(kmh(max_speed)),
    }
}

pub(crate) const FAMILY: Family = Family {
    name: "Stemme S12",
    presets: &[Preset {
        id: "stemme-s12",
        name: "Stemme S12",
        alternative_names: &["S12"],
        // First manual, page 1-11
        typical_empty_mass: Some(kg(690.)),
        // Maintenance manual, page 6-5, and G06CE, page 5: the rearmost position of the
        // seats. The arm is -700 mm in the foremost position (Manual, page 6-10).
        seats: Some(Seats::SideBySide {
            arm: Some(mm(-640.)),
        }),
        // G06CE, page 5, and Manual, page 6-8, for the compartments behind the seats.
        // The compartment in the tail boom takes 20 kg with an arm of 1900 mm (Manual,
        // page 6-10). G06CE gives 1990 mm for it.
        baggage_arm: Some(mm(0.)),
        // Manual, page 1-8
        engine: Some(Engine::SelfLaunch(Drive::Petrol)),
        fuel: Some(Fuel {
            // Manual, page 2-5: the wing tanks and the feeder tank without the unusable
            // fuel
            capacity: Some(liters(2. * 60. + 6. - 1.4)),
            // Manual, page 1-11, at maximum continuous power. It is 33 L/h at takeoff
            // power and 20.4 L/h at 75 % power.
            consumption_per_hour: Some(liters(27.2)),
            // G06CE, page 6
            arm: Some(mm(200.)),
        }),
        configurations: &[PresetConfiguration {
            id: "25m",
            name: Some("25 m"),
            weglide_id: Some(534),
            // Manual, page 1-9
            wing_area: Some(m2(19.95)),
            // DMSt, page 1
            dmst_index: Some(114.),
            // OLC
            olc_handicap: Some(114.),
            // Manual, page 2-13
            max_takeoff_mass: Some(kg(900.)),
            // Manual, page 2-13 (mass), and G06CE, page 6 (arm). The pilot can fill and
            // empty the tank only on the ground (Manual, page 7-38).
            water_tanks: Some(&[WaterTank {
                name: "Trim",
                capacity: liters(15.),
                dump_time: None,
                arm: Some(mm(5000.)),
            }]),
            // Manual, pages 5-2 and 5-4, for flap L with retracted airbrakes and landing
            // gear, and with the center of gravity at the front
            stall_speed: Some(StallSpeed {
                speed: kmh(80.),
                mass: Some(kg(900.)),
            }),
            // Manual, page 2-3
            min_approach_speed: Some(kmh(110.)),
            // Manual, pages 2-1 and 2-2. A winch launch and an aerotow are prohibited
            // (Manual, page 2-17).
            vra: Some(kmh(180.)),
            va: Some(kmh(180.)),
            max_landing_gear_speed: Some(kmh(140.)),
            // Manual, page 4-53
            vne: Some(Vne {
                speed: kmh(270.),
                constant_up_to: Some(meters(2000.)),
                table: &[],
            }),
            // Manual, pages 2-15 and 4-35
            max_airbrake_speed: Some(kmh(270.)),
            // Manual, pages 2-1 and 2-2
            flaps: Some(Flaps::Settings {
                reference_mass: None,
                settings: &[
                    flap("-10", 270.),
                    flap("-5", 270.),
                    flap("0", 270.),
                    flap("+5", 180.),
                    flap("+10", 180.),
                    flap("L", 140.),
                ],
            }),
            // Manual, page 2-14
            center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                CenterOfGravityRange {
                    forward: mm(265.),
                    aft: mm(420.),
                },
            )),
            // Manual, page 5-18. This is the polar of the S10 with 23 m, an exception to
            // the conventions. The manual prints it only for information, because the
            // performance evaluation for the S12 is pending. The S12 is too heavy for the
            // other curve, which is for 700 kg. The printed wing loading of 45 kg/m² is
            // also the one of the S10.
            ..PresetConfiguration::with_polar(Polar::from_points(
                [
                    (kmh(90.), mps(0.52)),
                    (kmh(130.), mps(0.77)),
                    (kmh(170.), mps(1.3)),
                ],
                kg(850.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
