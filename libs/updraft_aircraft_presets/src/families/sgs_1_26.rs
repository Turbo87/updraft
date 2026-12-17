use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne,
};
use updraft_units::{Area, Length, Speed};

// Sources:
//
// - "Manual": The 1-26 Sailplane, Flight, Erection, Maintenance Manual, models A
//   thru E, Schweizer Aircraft Corp., January 1978
// - "FAA 1G10": FAA type certificate data sheet 1G10, revision 7, November 2010
// - "Johnson report": Richard H. Johnson, A Flight Test Evaluation of the
//   Schweizer 1-26 E, Soaring, February 1977
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root (FAA
// 1G10, page 2).
//
// The SGS 1-26A is the kit version of the SGS 1-26, and the SGS 1-26C is the kit
// version of the SGS 1-26B. The kit versions have the same limits (FAA 1G10, pages
// 1 and 3).

const fn mph(value: f64) -> Speed {
    Speed::from_miles_per_hour(value)
}

const fn feet_per_minute(value: f64) -> Speed {
    Speed::from_feet_per_minute(value)
}

const fn inches(value: f64) -> Length {
    mm(value * 25.4)
}

const BASE_PRESET: Preset = Preset {
    // FAA 1G10, pages 1 and 2. They also say that the aircraft has no baggage
    // compartment.
    seats: Some(Seats::One {
        arm: Some(inches(-4.4)),
    }),
    // Manual, page 23, describes an optional lead bar in the front, but gives no mass
    // and no arm.
    trim_ballast: None,
    // The manual describes no engine.
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

/// The values that all variants share.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    weglide_id: Some(556),
    // Johnson report, page 34, figure 2, which gives a wing loading of 3.88 lb/ft² for
    // 620 lb. This is 160 ft². The manual and FAA 1G10 do not give the area.
    wing_area: Some(Area::from_square_feet(160.)),
    // DMSt, page 6
    dmst_index: Some(63.),
    // The manual describes no water tanks and no flaps. The landing gear is fixed.
    water_tanks: Some(&[]),
    flaps: Some(Flaps::None),
    // FAA 1G10, pages 1 and 2
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: inches(15.6),
        aft: inches(20.),
    })),
    // Johnson report, page 34, figure 2, for an SGS 1-26E. The other variants use the
    // same polar, because the report finds the same performance for an older SGS 1-26
    // up to 75 kt. Its mass is above the maximum takeoff mass of the variants before
    // the SGS 1-26D.
    //
    // The presets do not use the curves in the manual, page 4, because their sink
    // rates are much lower than the measured ones. At 90 mph and 700 lb, they are about
    // 18 % lower.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kt(45.), feet_per_minute(211.)),
            (kt(60.), feet_per_minute(350.)),
            (kt(80.), feet_per_minute(720.)),
        ],
        lb(620.),
    ))
};

/// The values that the variants with spoilers share: the SGS 1-26, A, B, and C.
const SPOILERS: PresetConfiguration = PresetConfiguration {
    // OLC, which names only the variants A, B, and C
    olc_handicap: Some(61.),
    // Manual, page 4, lower end of the curve for 575 lb. The example on page 6 gives
    // 28 mph without a mass.
    stall_speed: Some(StallSpeed {
        speed: mph(30.),
        mass: Some(lb(575.)),
    }),
    // Manual, page 9, "Speed to begin maneuvering with caution"
    va: Some(mph(65.)),
    // Manual, page 5, and FAA 1G10, page 1. They do not give an altitude for
    // V<sub>NE</sub>.
    vne: Some(Vne {
        speed: mph(104.),
        constant_up_to: None,
        table: &[],
    }),
    max_winch_launch_speed: Some(mph(60.)),
    max_aerotow_speed: Some(mph(95.)),
    max_airbrake_speed: Some(mph(104.)),
    ..BASE
};

pub(crate) const FAMILY: Family = Family {
    name: "SGS 1-26",
    presets: &[
        Preset {
            id: "sgs-1-26",
            name: "SGS 1-26",
            alternative_names: &["SGS 1-26A", "Schweizer 1-26", "Schweizer SGS 1-26"],
            typical_empty_mass: Some(kg(161.)),
            configurations: &[PresetConfiguration {
                // Manual, page 5, and FAA 1G10, page 1
                max_takeoff_mass: Some(lb(575.)),
                ..SPOILERS
            }],
            ..BASE_PRESET
        },
        // The wing has a metal skin.
        Preset {
            id: "sgs-1-26b",
            name: "SGS 1-26B / C",
            alternative_names: &["SGS 1-26B", "SGS 1-26C"],
            // Manual, page 24. The value is only an example for the lift of the wind on a
            // parked 1-26.
            typical_empty_mass: Some(lb(380.)),
            configurations: &[PresetConfiguration {
                // Manual, page 5, and FAA 1G10, page 1
                max_takeoff_mass: Some(lb(600.)),
                ..SPOILERS
            }],
            ..BASE_PRESET
        },
        // These variants have airbrakes instead of spoilers. The SGS 1-26E has another
        // rear fuselage than the SGS 1-26D, but the same limits (manual, page 19, and FAA
        // 1G10, pages 1 and 2).
        Preset {
            id: "sgs-1-26e",
            name: "SGS 1-26D / E",
            alternative_names: &["SGS 1-26D", "SGS 1-26E"],
            typical_empty_mass: Some(kg(202.)),
            configurations: &[PresetConfiguration {
                // OLC
                olc_handicap: Some(63.),
                // Manual, page 4, lower end of the curve of the sink rate for 700 lb
                stall_speed: Some(StallSpeed {
                    speed: mph(31.5),
                    mass: Some(lb(700.)),
                }),
                // Manual, page 21, speed for cautionary maneuvering. The diagram on page 22
                // gives 69 mph.
                va: Some(mph(68.)),
                // Manual, pages 5 and 19, and FAA 1G10, page 2. They do not give an altitude
                // for V<sub>NE</sub>.
                max_takeoff_mass: Some(lb(700.)),
                vne: Some(Vne {
                    speed: mph(114.),
                    constant_up_to: None,
                    table: &[],
                }),
                max_winch_launch_speed: Some(mph(63.)),
                max_aerotow_speed: Some(mph(114.)),
                max_airbrake_speed: Some(mph(114.)),
                ..BASE
            }],
            ..BASE_PRESET
        },
    ],
};
