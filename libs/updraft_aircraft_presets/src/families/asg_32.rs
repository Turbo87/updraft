use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "Mi manual": Flight Manual ASG 32 Mi, December 2015. Technical note 4 replaces
//   it with the edition of September 2017, of which only the pages of technical
//   note 8 were available. They do not change the values that the presets use.
// - "EASA.A.599": Type certificate data sheet EASA.A.599, issue 07, July 2024
// - "G00074CE": FAA type certificate data sheet G00074CE, revision 1, May 2022, for
//   the ASG 32 and the ASG 32 Mi
// - "Brochure": ASG 32, ASG 32 Mi, and ASG 32 El, Alexander Schleicher, March 2019
// - "Mi web page" and "El web page": ASG 32 Mi, which also has the data of the ASG 32,
//   and ASG 32 El, Alexander Schleicher, retrieved on 2026-12-17
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// A page number without the name of a source is a page of the Mi manual.
//
// The complete manuals of the ASG 32 and the ASG 32 El were not available. Both
// have the span, the wing area, the length, the maximum mass, the speed limits, and
// the center of gravity limits of the ASG 32 Mi (EASA.A.599, pages 5, 6, 10, 11, 12,
// and 16 to 18). They therefore share the other values of the Mi manual, except the
// fuel.
//
// All arms have the same datum: the leading edge of the wing at the root rib.

/// The values that all variants share. Winglets are a standard part of the wing.
const CONFIGURATION: PresetConfiguration = PresetConfiguration {
    id: "default",
    // EASA.A.599, pages 5, 10, and 16
    wing_area: Some(m2(15.7)),
    // DMSt, page 8
    dmst_index: Some(120.),
    // OLC
    olc_handicap: Some(119.),
    // EASA.A.599, pages 6, 11, and 18
    max_takeoff_mass: Some(kg(850.)),
    // Page 4.39 (capacities), page 2.13 (dump times), and page 4.43 (arms). The arm of
    // the wing tanks is valid for full tanks. The tail tank is an option.
    water_tanks: Some(&[
        WaterTank {
            name: "Wing",
            capacity: liters(2. * 60.),
            dump_time: Some(seconds(360)),
            arm: Some(mm(145.)),
        },
        WaterTank {
            name: "Tail",
            capacity: liters(5.),
            dump_time: Some(seconds(120)),
            arm: Some(mm(5678.)),
        },
    ]),
    // Page 5.4, flap L
    stall_speed: Some(StallSpeed {
        speed: kmh(69.),
        mass: Some(kg(750.)),
    }),
    // Page 2.4
    min_approach_speed: Some(kmh(100.)),
    // EASA.A.599, pages 5, 11, and 17
    vra: Some(kmh(180.)),
    va: Some(kmh(180.)),
    max_winch_launch_speed: Some(kmh(140.)),
    max_aerotow_speed: Some(kmh(180.)),
    max_landing_gear_speed: Some(kmh(180.)),
    // Page 4.44. With water in the wings, the maximum altitude is 5000 m (page 2.13).
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: Some(meters(5000.)),
        table: &[],
    }),
    // Page 2.9, as the speed for the load factors with extended airbrakes
    max_airbrake_speed: Some(kmh(270.)),
    // EASA.A.599, pages 5, 11, and 17 (maximum speeds). The switch speeds are the
    // lines in the diagram on page 5.14, which is a preliminary estimate. The manual
    // recommends setting 6 only for tight circles and for the landing (page 5.15), so
    // it gives no lower end for setting 5.
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(750.)),
        settings: &[
            flap("1", Some(168.), 270.),
            flap("2", Some(132.), 270.),
            flap("3", Some(106.), 270.),
            flap("4", Some(87.), 270.),
            flap("5", None, 180.),
            flap("6", None, 180.),
            flap("L", None, 150.),
        ],
    }),
    // EASA.A.599, pages 6, 12, and 18
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(156.),
        aft: mm(385.),
    })),
    // Brochure, page 2, the lower of the two masses. The curve is based on a
    // measurement of the Idaflieg in 2018. The polar on page 5.11 is only a preliminary
    // estimate.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.60)),
            (kmh(130.), mps(0.71)),
            (kmh(170.), mps(1.23)),
        ],
        kg(750.),
    ))
};

const fn flap(name: &'static str, switch_speed: Option<f64>, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: match switch_speed {
            Some(speed) => Some(kmh(speed)),
            None => None,
        },
        max_speed: Some(kmh(max_speed)),
    }
}

/// The loading of all variants.
///
/// The arms come from G00074CE, pages 2 and 3. This sheet does not contain the
/// ASG 32 El, but its fuselage has the same length.
const LOADING: Preset = Preset {
    // The middle of the printed ranges, which are -1430 to -1550 mm for the front seat
    // and -450 to -480 mm for the rear seat
    seats: Some(Seats::Tandem {
        front_arm: Some(mm(-(1430. + 1550.) / 2.)),
        rear_arm: Some(mm(-(450. + 480.) / 2.)),
    }),
    // The compartment at the spar. The optional stowage at the rear end of the engine
    // bay takes 1.8 kg with an arm of 2250 mm.
    baggage_arm: Some(mm(110.)),
    // Page 7.19. No source gives the arm of the plates in front of the pedals. The fin
    // also has a compartment for a battery or a trim weight of up to 10 kg, with an arm
    // of 5617 mm.
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(9.),
        piece_mass: Some(kg(1.)),
        arm: None,
    }),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "ASG 32",
    presets: &[
        Preset {
            id: "asg-32",
            name: "ASG 32",
            // Mi web page
            typical_empty_mass: Some(kg(490.)),
            engine: Some(Engine::None),
            configurations: &[PresetConfiguration {
                weglide_id: Some(334),
                ..CONFIGURATION
            }],
            ..LOADING
        },
        Preset {
            id: "asg-32-el",
            name: "ASG 32 El",
            // El web page
            typical_empty_mass: Some(kg(585.)),
            // EASA.A.599, page 10
            engine: Some(Engine::Sustainer(Drive::Electric)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(335),
                ..CONFIGURATION
            }],
            ..LOADING
        },
        Preset {
            id: "asg-32-mi",
            name: "ASG 32 Mi",
            // EASA.A.599, page 16
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            // The fuselage tank. One or two wing tanks with 15 L each and an arm of
            // 180 mm are an option (G00074CE, page 3).
            fuel: Some(Fuel {
                // EASA.A.599, page 17: total minus unusable fuel. Page 2.6 gives 14 L
                // as the usable fuel, but the placard on page 2.16 gives it as the
                // capacity of the tank.
                capacity: Some(liters(14. - 0.4)),
                // Page 5.17, for climbs with 19 L/h at takeoff power for 9 minutes and
                // 13 L/h at maximum continuous power for the rest of one hour. The
                // consumption is 12 L/h in cruise (page 5.18).
                consumption_per_hour: Some(liters((19. * 9. + 13. * 51.) / 60.)),
                // G00074CE, page 3
                arm: Some(mm(290.)),
            }),
            typical_empty_mass: Some(kg(545.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(336),
                ..CONFIGURATION
            }],
            ..LOADING
        },
    ],
};
