use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
};

// Sources:
//
// - "Manual": Flight Manual SZD-30, 1967, English edition with the changes of
//   bulletin BE-035/30/2010
// - "Polish manual": Instrukcja użytkowania w locie SZD-30, without a date, with
//   reduced limits for aircraft after 25 years of operation
// - "Maintenance manual": Technical Description, Technical Service Manual SZD-30,
//   issue IV, 1974, Polish edition with changes up to April 1992
// - "BE-035": Bulletin BE-035/30/2010, Zakład Szybowcowy "Jeżów", English edition
// - "BG-32/2": Polish type certificate data sheet BG-32/2 for the SZD-30, issue 1,
//   February 2004
// - "BG-117/1": Polish type certificate data sheet BG-117/1 for the SZD-30C, issue
//   2, February 2004
// - "BGA sheet": BGA glider data sheet Pirat (SZD 30), 1973, with changes up to July
//   2011
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// EASA.A.319, issue 02, November 2018, pages 15 and 16, refers to the two Polish
// data sheets for the limits, and to BE-035 for the operation.
//
// BE-035 reduces most speed limits of all SZD-30 and SZD-30C because of the age of
// the wooden structure. The data sheets still have the older limits, for example a
// VNE of 250 km/h.
//
// The flight manual of the SZD-30C, 1978, was not available.
//
// All arms have the same datum: the leading edge of the center wing section.
//
// The SZD-30B is missing. The manufacturer's list of bulletins names it, but no
// available source describes it.

/// The values that both variants share.
const fn base(forward: f64, aft: f64) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        weglide_id: Some(202),
        // BG-32/2 and BG-117/1, page 2
        wing_area: Some(m2(13.8)),
        max_takeoff_mass: Some(kg(370.)),
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(forward),
            aft: mm(aft),
        })),
        // DMSt, page 6
        dmst_index: Some(86.),
        // OLC
        olc_handicap: Some(86.),
        // The manual, the Polish manual, and the data sheets describe no water tanks and
        // no flaps.
        water_tanks: Some(&[]),
        flaps: Some(Flaps::None),
        // Manual, page 4-15, which gives 85 to 90 km/h. The SZD-30C has the same wing and
        // the same maximum mass.
        min_approach_speed: Some(kmh(85.)),
        // BE-035, enclosure 3, which does not give an altitude for the VNE. The landing
        // gear is fixed (data sheets, page 1), so it has no maximum speed.
        vne: Some(Vne {
            speed: kmh(195.),
            constant_up_to: None,
            table: &[],
        }),
        vra: Some(kmh(135.)),
        va: Some(kmh(135.)),
        max_winch_launch_speed: Some(kmh(120.)),
        max_aerotow_speed: Some(kmh(140.)),
        // BE-035, enclosure 3, for the extension and the retraction. Extended airbrakes
        // are permitted up to 195 km/h (enclosures 1 and 2).
        max_airbrake_speed: Some(kmh(150.)),
        // Manual, page 3-1. The SZD-30C has the same wing area, span, and airfoils (data
        // sheets, pages 1 and 2).
        ..PresetConfiguration::with_polar(Polar::from_points(
            [
                (kmh(80.), mps(0.72)),
                (kmh(120.), mps(1.45)),
                (kmh(150.), mps(2.46)),
            ],
            kg(340.),
        ))
    }
}

pub(crate) const FAMILY: Family = Family {
    name: "Pirat",
    presets: &[
        Preset {
            id: "pirat",
            name: "SZD-30 Pirat",
            alternative_names: &["SZD-30", "Pirat"],
            // The BGA sheet gives 277 mm in front of the datum. This does not agree with the
            // limits: a load of 65 kg, the minimum (BG-32/2, page 2), puts the center of
            // gravity behind the aft limit.
            seats: Some(Seats::One { arm: None }),
            // Maintenance manual, appendix 3, page 3. The ballast is an option for light
            // pilots, and its two weights are installed together. No source gives the arm.
            trim_ballast: Some(TrimBallast {
                name: "Nose",
                max_mass: kg(3.3),
                piece_mass: Some(kg(3.3)),
                arm: None,
            }),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(260.)),
            configurations: &[PresetConfiguration {
                // Manual, page 3-1
                stall_speed: Some(StallSpeed {
                    speed: kmh(60.),
                    mass: Some(kg(340.)),
                }),
                // BG-32/2, page 2, and Polish manual, page 5. The manual, page 2-1, prints 28.5
                // to 46.6 cm, which does not agree with its limits in percent of the mean
                // aerodynamic chord.
                ..base(270., 416.)
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "pirat-c",
            name: "SZD-30C Pirat",
            alternative_names: &["SZD-30C", "Pirat C"],
            seats: Some(Seats::One { arm: None }),
            // BG-117/1, page 2, gives limits for the empty aircraft with trim ballast, but not
            // the mass of the ballast.
            trim_ballast: None,
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(260.)),
            configurations: &[PresetConfiguration {
                // BE-035, enclosure 2, as the minimum speed at the maximum mass
                stall_speed: Some(StallSpeed {
                    speed: kmh(65.),
                    mass: Some(kg(370.)),
                }),
                // BG-117/1, page 2
                ..base(269., 402.)
            }],
            ..Preset::EMPTY
        },
    ],
};
