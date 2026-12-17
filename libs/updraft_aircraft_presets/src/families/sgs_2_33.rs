use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
};
use updraft_units::{Area, Length, Speed};

// Sources:
//
// - "Manual": Sailplane Flight Manual for the SGS 2-33, 2-33A and 2-33B Sailplane,
//   Form No. SSP-PH-4, K & L Soaring, revision of February 2022
// - "1978 manual": The 2-33 Sailplane, Flight, Erection, Maintenance Manual, Form
//   F-114, Schweizer Aircraft Corp., March 1978
// - "FAA G2EA": FAA type certificate data sheet G2EA, revision 6, November 2021
// - "Ballast form": K & L Soaring form I-4606A, Calculated Weight and Balance (33011
//   Removable Ballast), revision of December 2015
// - "RCAF manual": Operating Manual A-CR-CCP-402/MB-001, 2-33 Schweizer Aircraft
//   Operating Instructions, Royal Canadian Air Force, January 2017
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root. The manual
// and the ballast form give fuselage stations, and the datum is at station 66.34
// (manual, page 30).
//
// The SGS 2-33A has another rudder than the SGS 2-33, and the SGS 2-33AK is the kit
// version of the SGS 2-33A. The three variants have the same limits (FAA G2EA, pages 1
// and 2), so they share one preset.

const fn mph(value: f64) -> Speed {
    Speed::from_miles_per_hour(value)
}

const fn feet_per_second(value: f64) -> Speed {
    Speed::from_feet_per_minute(value * 60.)
}

const fn inches(value: f64) -> Length {
    mm(value * 25.4)
}

/// Converts a fuselage station in inches to an arm.
const fn station(value: f64) -> Length {
    inches(value - 66.34)
}

const BASE_PRESET: Preset = Preset {
    // The manual, page 28, permits no baggage.
    baggage_arm: None,
    // The manual describes no engine.
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

/// The values that all variants share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        weglide_id: Some(560),
        // Manual, page 8
        wing_area: Some(Area::from_square_feet(219.48)),
        // DMSt, page 9
        dmst_index: Some(54.),
        // Manual, page 16, normal landing approach speed
        min_approach_speed: Some(mph(55.)),
        // The manual describes no water tanks and no flaps. The landing gear is fixed.
        water_tanks: Some(&[]),
        flaps: Some(Flaps::None),
        // Manual, pages 11, 30, and 31
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: station(78.2),
            aft: station(86.1),
        })),
        ..PresetConfiguration::with_polar(polar)
    }
}

// The polars come from the diagram in the manual, page 26, which has one curve for each
// maximum mass. The manufacturer calculated these curves. No available source has a
// measured polar. The curves end at 90 mph. The best glide ratio of the diagram is
// 22.2. The text of the manual, page 16, gives 23.

pub(crate) const FAMILY: Family = Family {
    name: "SGS 2-33",
    presets: &[
        Preset {
            id: "sgs-2-33",
            name: "SGS 2-33",
            alternative_names: &[
                "2-33",
                "2-33A",
                "SGS 2-33A",
                "SGS 2-33AK",
                "Schweizer 2-33",
                "Schweizer 2-33A",
                "Schweizer SGS 2-33",
                "Schweizer SGS 2-33A",
            ],
            // RCAF manual, page 6-2. The value is only an example for the lift of the
            // wind on a parked 2-33.
            typical_empty_mass: Some(lb(600.)),
            // FAA G2EA, page 1, and manual, page 30
            seats: Some(Seats::Tandem {
                front_arm: Some(inches(-22.54)),
                rear_arm: Some(inches(8.36)),
            }),
            // Manual, pages 27 to 29, and ballast form. This is the optional installation
            // 33011 with one steel bar. The installation 33019 has the bar at station 10.43,
            // and the installation 33033 has two bars at station 10.88 (K & L Soaring forms
            // I-4606B and I-6025). The 1978 manual, page 1-12, gives station 14.75 for an
            // older lead bar.
            trim_ballast: Some(TrimBallast {
                name: "Nose",
                max_mass: lb(19.5),
                piece_mass: Some(lb(19.5)),
                arm: Some(station(13.05)),
            }),
            configurations: &[PresetConfiguration {
                // OLC, which names only the SGS 2-33 and the SGS 2-33A
                olc_handicap: Some(54.),
                // Manual, pages 8 and 11, and FAA G2EA, page 1. The limit is 1080 lb for
                // aircraft with the kit 33928 and wings of at least 155 lb each. These aircraft
                // have the speed limits of the SGS 2-33B.
                max_takeoff_mass: Some(lb(1040.)),
                // Manual, page 10. VRA is the start of the yellow arc. The sources give no
                // altitude for VNE. The 1978 manual, page 1-6, gives a stall speed of 33 mph.
                stall_speed: Some(StallSpeed {
                    speed: mph(38.),
                    mass: Some(lb(1040.)),
                }),
                vra: Some(mph(65.)),
                va: Some(mph(65.)),
                vne: Some(Vne {
                    speed: mph(98.),
                    constant_up_to: None,
                    table: &[],
                }),
                max_winch_launch_speed: Some(mph(69.)),
                max_aerotow_speed: Some(mph(98.)),
                // 1978 manual, pages 1-5 and 1-9
                max_airbrake_speed: Some(mph(98.)),
                ..base(Polar::from_points(
                    [
                        (mph(55.), feet_per_second(3.66)),
                        (mph(75.), feet_per_second(6.74)),
                        (mph(88.), feet_per_second(10.05)),
                    ],
                    lb(1040.),
                ))
            }],
            ..BASE_PRESET
        },
        // This variant has a fuselage that is 5 in longer between the seats, a nose wheel, and
        // a tow hook further forward (manual, page 7, and FAA G2EA, page 1). An SGS 2-33 or
        // SGS 2-33A can also have the nose wheel and this hook as a retrofit.
        Preset {
            id: "sgs-2-33b",
            name: "SGS 2-33B",
            alternative_names: &["2-33B", "Schweizer 2-33B", "Schweizer SGS 2-33B"],
            // RCAF manual, page 6-2. The value is only an example for the lift of the
            // wind on a parked 2-33.
            typical_empty_mass: Some(lb(600.)),
            // FAA G2EA, page 1, and manual, page 31. The rear arm is the value for the
            // rearmost position of the adjustable seat. It is 3.86 in for the foremost
            // position.
            seats: Some(Seats::Tandem {
                front_arm: Some(inches(-27.54)),
                rear_arm: Some(inches(8.36)),
            }),
            // Manual, pages 27 and 28, for the installation 33011, as for the SGS 2-33. The
            // installation 33033 has two bars. The arm is empty, because the manual, page 29, gives
            // the same station for the ballast as for the SGS 2-33, although the nose of the
            // SGS 2-33B is 5 in further forward.
            trim_ballast: Some(TrimBallast {
                name: "Nose",
                max_mass: lb(19.5),
                piece_mass: Some(lb(19.5)),
                arm: None,
            }),
            configurations: &[PresetConfiguration {
                // Manual, pages 8 and 11, and FAA G2EA, page 2
                max_takeoff_mass: Some(lb(1080.)),
                // Manual, page 10. VRA is the start of the yellow arc. The sources give no
                // altitude for VNE.
                stall_speed: Some(StallSpeed {
                    speed: mph(39.),
                    mass: Some(lb(1080.)),
                }),
                vra: Some(mph(66.)),
                va: Some(mph(66.)),
                vne: Some(Vne {
                    speed: mph(100.),
                    constant_up_to: None,
                    table: &[],
                }),
                // The manual, page 11, prohibits the hook at the nose for a winch launch.
                max_winch_launch_speed: Some(mph(70.)),
                max_aerotow_speed: Some(mph(100.)),
                // RCAF manual, page 2-1, for an SGS 2-33A with a maximum mass of 1080 lb. The SGS
                // 2-33B has the same wing (FAA G2EA, page 2, note 6).
                max_airbrake_speed: Some(mph(100.)),
                ..base(Polar::from_points(
                    [
                        (mph(55.), feet_per_second(3.66)),
                        (mph(75.), feet_per_second(6.6)),
                        (mph(88.), feet_per_second(9.71)),
                    ],
                    lb(1080.),
                ))
            }],
            ..BASE_PRESET
        },
    ],
};
