use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
};

// Sources:
//
// - "503 manual": Flight Manual and Maintenance Manual Taurus 503, June 2006,
//   revision 2, September 2010
// - "Electro manual": Flight Manual and Maintenance Manual Taurus Electro,
//   October 2012, revision 3, April 2015
// - "Data sheet": Slovenian type certificate data sheet TC 02/001 - AT/ULN 04,
//   revision 6, February 2016, for both variants as microlights
// - "German data sheet": DULV data sheet 716-08 1, November 2015, for the Taurus
//   503 as a microlight
// - "LSA information": Pipistrel USA, Taurus Information Pack, revision 01, May
//   2012, and Taurus Electro G2 Information Pack, revision 0, November 2013
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// A page number without the name of a manual is valid for both manuals. The datum
// is the leading edge of the wing root in both manuals and in the data sheet.
//
// The presets have the limits of the microlights with a parachute rescue system.
// Light sport aircraft have other limits. Comments name the ones that differ much.
//
// The Taurus Electro G4 has no preset, because no document with a polar was
// available for it.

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

/// The values that both variants share. They have the same wing.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    weglide_id: Some(280),
    // Page 10. Revision 0 of the 503 manual gives 12.33 m².
    wing_area: Some(m2(12.26)),
    // DMSt, page 8
    dmst_index: Some(99.),
    // OLC
    olc_handicap: Some(99.),
    // Data sheet, page 4, and 503 manual, page 17. The limit is 450 kg without a
    // parachute rescue system (German data sheet, page 4), and 550 kg for a light
    // sport aircraft (LSA information, page 4 of both documents). The Electro
    // manual, page 17, gives only 550 kg.
    max_takeoff_mass: Some(kg(472.5)),
    // The only water is the ballast in the nose (503 manual, page 68, and Electro
    // manual, page 66).
    water_tanks: Some(&[]),
    // 503 manual, page 46, for flap L at the maximum mass. The Electro manual, page
    // 44, gives the same speed for 550 kg, but the data sheet, page 3, gives it for
    // the Electro with 472.5 kg.
    stall_speed: Some(StallSpeed {
        speed: kmh(63.),
        mass: Some(kg(472.5)),
    }),
    // 503 manual, page 42, and Electro manual, page 40, which give 90 to 95 km/h
    min_approach_speed: Some(kmh(90.)),
    // Page 14. The LSA information for the Electro, page 6, gives 152 km/h for V_RA,
    // V_A, and the airbrakes of a light sport aircraft.
    vra: Some(kmh(163.)),
    va: Some(kmh(163.)),
    max_landing_gear_speed: Some(kmh(163.)),
    // 503 manual, page 53, and Electro manual, page 51. A hook for the winch is
    // an option (LSA information, page 10 for the 503 and page 12 for the Electro),
    // but no source gives a speed for the winch launch.
    max_aerotow_speed: Some(kmh(150.)),
    // Page 15, for the standard atmosphere. A light sport aircraft has a limit of
    // 222 km/h (LSA information, page 6 of both documents).
    vne: Some(Vne {
        speed: kmh(225.),
        constant_up_to: Some(meters(0.)),
        table: &[
            (meters(500.), kmh(220.)),
            (meters(1000.), kmh(215.)),
            (meters(1500.), kmh(210.)),
            (meters(2000.), kmh(205.)),
            (meters(2500.), kmh(201.)),
            (meters(3000.), kmh(196.)),
            (meters(3500.), kmh(191.)),
            (meters(4000.), kmh(187.)),
            (meters(4500.), kmh(182.)),
            (meters(5000.), kmh(178.)),
        ],
    }),
    // Page 14. Extended airbrakes are permitted up to V_NE.
    max_airbrake_speed: Some(kmh(163.)),
    // 503 manual, page 68, and Electro manual, page 66 (switch speeds without a
    // mass), and page 14 (maximum speeds). The settings -5 and 0 have no limit below
    // V_NE.
    flaps: Some(Flaps::Settings {
        reference_mass: None,
        settings: &[
            flap("-5", Some(150.), 225.),
            flap("0", Some(120.), 225.),
            flap("+5", Some(90.), 130.),
            flap("T", Some(80.), 130.),
            flap("L", None, 110.),
        ],
    }),
    // Page 18. Revision 0 of the 503 manual gives 203 to 420 mm.
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(238.),
        aft: mm(429.),
    })),
    // 503 manual, page 52, and Electro manual, page 50, contain the same curve.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(95.), mps(0.7)),
            (kmh(130.), mps(1.)),
            (kmh(170.), mps(1.9)),
        ],
        kg(472.),
    ))
};

/// The loading that both variants share (503 manual, page 61, and Electro manual,
/// page 59).
const LOADING: Preset = Preset {
    // This is the arm of a pilot without a passenger. It is -541 mm for two persons.
    seats: Some(Seats::SideBySide {
        arm: Some(mm(-550.)),
    }),
    baggage_arm: Some(mm(150.)),
    // A removable water reservoir
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(9.),
        piece_mass: None,
        arm: Some(mm(-1800.)),
    }),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "Taurus",
    presets: &[
        Preset {
            id: "taurus",
            name: "Taurus 503",
            alternative_names: &["Taurus M", "Taurus M503"],
            // 503 manual, page 69
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // 503 manual, page 72: total minus unusable fuel. A second tank of 30 L
                // is an option, and the unusable fuel is then 5 L.
                capacity: Some(liters(30. - 2.)),
                // 503 manual, page 53, at full power
                consumption_per_hour: Some(liters(18.)),
                // 503 manual, page 61
                arm: Some(mm(215.)),
            }),
            typical_empty_mass: Some(kg(285.)),
            configurations: &[BASE],
            ..LOADING
        },
        Preset {
            id: "taurus-electro",
            name: "Taurus Electro",
            alternative_names: &["Taurus Electro G2"],
            // Electro manual, page 17, with the parachute rescue system and the standard
            // batteries
            typical_empty_mass: Some(kg(306.)),
            // Electro manual, page 16
            engine: Some(Engine::SelfLaunch(Drive::Electric)),
            configurations: &[BASE],
            ..LOADING
        },
    ],
};
