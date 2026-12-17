use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, Vne, WaterTank,
};

// Sources:
//
// - "EASA.A.213": Type certificate data sheet EASA.A.213, issue 06, November 2025
// - "Web page": ASH 30 Mi, Alexander Schleicher, retrieved on 2026-12-16
// - "Brochure": ASH 30 Mi, Alexander Schleicher, April 2015, German edition
// - "ASG 32 Mi manual": Flight Manual ASG 32 Mi, December 2015
// - "EASA.A.599": Type certificate data sheet EASA.A.599, issue 07, July 2024, for the
//   ASG 32 Mi
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-16, which has no page numbers
//
// The flight manual and the maintenance manual of the ASH 30 Mi (December 2015) were
// not available. The technical notes 1 to 9 contain only a few of their pages.
//
// No source gives these values:
//
// - The stall speed, the approach speed, and the maximum airbrake speed
// - The altitude for the constant V_NE, and the speeds above it
// - The switch speeds of the flaps
// - The dump time of the water tanks, and the capacity of the optional tank in the fin
// - The arms of the loads, the trim ballast, and the removable equipment

const fn flap(name: &'static str, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: Some(kmh(max_speed)),
    }
}

pub(crate) const FAMILY: Family = Family {
    name: "ASH 30",
    presets: &[Preset {
        id: "ash-30-mi",
        name: "ASH 30 Mi",
        alternative_names: &["ASH 30"],
        // EASA.A.213, pages 30 and 31
        seats: Some(Seats::Tandem {
            front_arm: None,
            rear_arm: None,
        }),
        // EASA.A.213, pages 27 and 29
        engine: Some(Engine::SelfLaunch(Drive::Petrol)),
        // The fuselage tank. Wing tanks with 15 L on each side are an option (EASA.A.213,
        // page 29, and web page).
        fuel: Some(Fuel {
            // EASA.A.213, page 29: total minus unusable fuel
            capacity: Some(liters(14. - 0.4)),
            // ASG 32 Mi manual, page 5.17, for climbs with 19 L/h at takeoff power for 9
            // minutes and 13 L/h at maximum continuous power for the rest of one hour.
            // The consumption is 12 L/h in cruise (page 5.18). The ASG 32 Mi has the same
            // engine and the same propellers (EASA.A.213, page 29, and EASA.A.599, pages
            // 16 and 17). The web page of the ASH 30 Mi gives almost one hour of engine
            // time for the fuselage tank.
            consumption_per_hour: Some(liters((19. * 9. + 13. * 51.) / 60.)),
            arm: None,
        }),
        typical_empty_mass: Some(kg(630.)),
        configurations: &[PresetConfiguration {
            id: "default",
            weglide_id: Some(375),
            // Web page and brochure, page 1
            wing_area: Some(m2(17.17)),
            // DMSt, page 1
            dmst_index: Some(124.),
            // OLC
            olc_handicap: Some(124.),
            // EASA.A.213, page 30
            max_takeoff_mass: Some(kg(850.)),
            // Web page and brochure, page 1
            water_tanks: Some(&[WaterTank {
                name: "Wing",
                capacity: liters(50.),
                dump_time: None,
                arm: None,
            }]),
            // EASA.A.213, page 30
            vra: Some(kmh(183.)),
            va: Some(kmh(183.)),
            max_winch_launch_speed: Some(kmh(130.)),
            max_aerotow_speed: Some(kmh(160.)),
            max_landing_gear_speed: Some(kmh(183.)),
            vne: Some(Vne {
                speed: kmh(270.),
                constant_up_to: None,
                table: &[],
            }),
            flaps: Some(Flaps::Settings {
                reference_mass: None,
                settings: &[
                    flap("1", 270.),
                    flap("2", 270.),
                    flap("3", 270.),
                    flap("4", 270.),
                    flap("5", 160.),
                    flap("6", 160.),
                    flap("L", 140.),
                ],
            }),
            center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                CenterOfGravityRange {
                    forward: mm(220.),
                    aft: mm(390.),
                },
            )),
            // Web page, diagram for 48.4 kg/m². The brochure, page 1, has the same curve
            // for 49.7 kg/m², but the mass for this wing loading is above the maximum
            // takeoff mass. The points start at 100 km/h, because a curve through the sink
            // rate at 90 km/h has a best glide ratio of only 59 to 60. The printed curve has
            // 63. The sink rate of the preset at 90 km/h is therefore 0.05 m/s too low.
            ..PresetConfiguration::with_polar(Polar::from_points(
                [
                    (kmh(100.), mps(0.44)),
                    (kmh(130.), mps(0.65)),
                    (kmh(170.), mps(1.13)),
                ],
                kg(48.4 * 17.17),
            ))
        }],
        ..Preset::EMPTY
    }],
};
