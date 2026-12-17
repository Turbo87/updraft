use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
};

// Sources:
//
// - "LBA 267": German type certificate data sheet 267, issue 4, July 1996
// - "English manual": Flight and Maintenance Manual AS-K 13, with the amendments
//   up to May 1992
// - "French manual": Manuel de vol et d'exploitation ASK 13, November 1966, with
//   the changes of the French authority SGAC. Its values are in metric units, and
//   the English manual has rounded values in mph, pounds, and inches.
// - "TN 7", "TN 7a", and "TN 15": technical notes 7, November 1975, 7a, January
//   1987, and 15, December 2005, with their pages of the German flight manual
// - "Schleicher": the page about the ASK 13 on the website of Alexander Schleicher,
//   retrieved 2026-12-13
// - "BGA sheet": BGA glider data sheet ASK 13, April 2025. The British Gliding
//   Association (BGA) made it from the manual. The preset uses it only for the arms
//   of the seats, because no other available source gives them.
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at rib 3.
//
// The aircraft from Jubi and from amateur builders have the same limits (LBA 267).
//
// A configuration for the open canopy of TN 15 is missing, because no source gives
// its polar. The manual page 9a says only that the sink rate is higher.

pub(crate) const FAMILY: Family = Family {
    name: "ASK 13",
    presets: &[Preset {
        id: "ask-13",
        name: "ASK 13",
        alternative_names: &["K 13"],
        // BGA sheet. The limits of the empty aircraft and the permitted loads in the
        // French manual, pages 5.4 and 1.3, agree with the rear arm, but they give about
        // -1040 mm for the front arm.
        seats: Some(Seats::Tandem {
            front_arm: Some(mm(-1067.)),
            rear_arm: Some(mm(0.)),
        }),
        // TN 7, page 4a, and English manual, page 11a. This weight is an option.
        // Aircraft with a nose wheel instead of the skid have two weights of 3.8 kg
        // (TN 7a, page 4b). No available source gives an arm.
        trim_ballast: Some(TrimBallast {
            name: "Nose",
            max_mass: kg(7.7),
            piece_mass: Some(kg(7.7)),
            arm: None,
        }),
        engine: Some(Engine::None),
        typical_empty_mass: Some(kg(290.)),
        configurations: &[PresetConfiguration {
            id: "default",
            weglide_id: Some(305),
            // French manual, page 1.2
            wing_area: Some(m2(17.5)),
            // DMSt, page 8
            dmst_index: Some(79.),
            // OLC
            olc_handicap: Some(79.),
            // French manual, page 2.1, and LBA 267, page 3
            max_takeoff_mass: Some(kg(480.)),
            // English manual, page 7, which gives 38 mph. This is the equivalent airspeed.
            // The airspeed indicator shows about 68 km/h (page 6). The French manual, page
            // 4.1, gives 59 km/h at 450 kg.
            stall_speed: Some(StallSpeed {
                speed: kmh(61.),
                mass: Some(lb(1040.)),
            }),
            // French manual, page 4.1, for 450 kg. The speed is 80 km/h for 365 kg. The
            // English manual, page 7, gives the same range as 50 to 55 mph.
            min_approach_speed: Some(kmh(90.)),
            // LBA 267, page 3
            va: Some(kmh(140.)),
            // French manual, page 2.1, and LBA 267, page 3. No source gives an altitude for
            // VNE.
            vra: Some(kmh(140.)),
            vne: Some(Vne {
                speed: kmh(200.),
                constant_up_to: None,
                table: &[],
            }),
            max_winch_launch_speed: Some(kmh(100.)),
            max_aerotow_speed: Some(kmh(140.)),
            // French manual, page 2.1
            max_airbrake_speed: Some(kmh(200.)),
            // The manuals describe no water tanks and no flaps. The landing gear is
            // fixed.
            water_tanks: Some(&[]),
            flaps: Some(Flaps::None),
            // French manual, page 2.1, and LBA 267, page 3
            center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                CenterOfGravityRange {
                    forward: mm(70.),
                    aft: mm(247.),
                },
            )),
            // Schleicher. The curve ends at 159 km/h.
            ..PresetConfiguration::with_polar(Polar::from_points(
                [
                    (kmh(90.), mps(0.92)),
                    (kmh(130.), mps(1.83)),
                    (kmh(150.), mps(2.68)),
                ],
                kg(470.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
