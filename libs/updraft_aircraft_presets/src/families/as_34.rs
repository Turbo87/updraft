use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, Flaps, Polar,
    Preset, PresetConfiguration, Seats, StallSpeed, Vne,
};

// Sources:
//
// - "EASA.A.034": Type certificate data sheet EASA.A.034, issue 04, December 2022
// - "TN 3": Technical note 3 of the AS 34 Me, August 2023, with the maintenance
//   manual pages that it changes
// - "Web page": AS 34 Me, Alexander Schleicher, retrieved on 2026-12-15
// - "Brochure": AS 34 Me, Alexander Schleicher, June 2021, English edition
// - "28-18 manual": Flight Manual ASW 28-18, October 2004, German edition
// - "28-18 E TN 24": Technical note 24 of the ASW 28-18 E, March 2023
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// The flight manual and the maintenance manual of the AS 34 Me (September 2021) were
// not available.
//
// The AS 34 Me is based on the ASW 28-18 and has new winglets and airbrakes with
// three panels (web page). EASA.A.034, pages 5, 7, and 13 to 16, gives the same
// spans, wing areas, maximum masses, and speed limits without the engine for the
// ASW 28-18 E and the AS 34 Me. 28-18 E TN 24 permits airbrakes and winglets with
// part numbers of the AS 34 Me for the ASW 28-18 E, and it changes no page with
// limits. The AS 34 Me therefore shares the stall speeds, the airbrake speed, and the
// polar with 15 m of the ASW 28-18. The green arc of the airspeed indicator also
// starts at 92 km/h for both (TN 3, maintenance page 12.8, and 28-18 manual, page
// 2.4).
//
// These values can be different from the ASW 28-18, so they stay empty:
//
// - The altitude for the constant V_NE. It comes from a flutter limit (28-18 manual,
//   page 4.31), and the AS 34 Me has its batteries in the wing.
// - The water tanks. The batteries use a part of the wing, and no source gives the
//   capacity of the tanks. The tanks in the wing and in the fin are an option
//   (brochure, pages 9 and 13).
//
// No source gives the arms of the loads or the trim ballast. The winglets are
// detachable, but the DMSt list, the OLC list, and WeGlide do not distinguish them.

/// The values that both spans share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // TN 3, maintenance page 12.8 (yellow triangle)
        min_approach_speed: Some(kmh(105.)),
        // EASA.A.034, pages 14 and 15
        vra: Some(kmh(200.)),
        va: Some(kmh(200.)),
        max_winch_launch_speed: Some(kmh(140.)),
        max_aerotow_speed: Some(kmh(170.)),
        max_landing_gear_speed: Some(kmh(200.)),
        vne: Some(Vne {
            speed: kmh(270.),
            constant_up_to: None,
            table: &[],
        }),
        // 28-18 manual, page 2.10, as the speed for the load factors with extended
        // airbrakes
        max_airbrake_speed: Some(kmh(270.)),
        // Web page
        flaps: Some(Flaps::None),
        // EASA.A.034, page 16
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(260.),
            aft: mm(406.),
        })),
        ..PresetConfiguration::with_polar(polar)
    }
}

pub(crate) const FAMILY: Family = Family {
    name: "AS 34",
    presets: &[Preset {
        id: "as-34-me",
        name: "AS 34 Me",
        // EASA.A.034, page 13
        seats: Some(Seats::One { arm: None }),
        // Web page (mass of about 33 kg for each of the two batteries). EASA.A.034, page
        // 16, permits the flight without them.
        propulsion_equipment: &[Equipment {
            name: "Propulsion batteries",
            mass: kg(2. * 33.),
            arm: None,
        }],
        // EASA.A.034, page 13
        engine: Some(Engine::SelfLaunch(Drive::Electric)),
        typical_empty_mass: Some(kg(300.)),
        configurations: &[
            PresetConfiguration {
                id: "15m",
                name: Some("15 m"),
                weglide_id: Some(504),
                // EASA.A.034, page 13
                wing_area: Some(m2(10.5)),
                // DMSt, page 4
                dmst_index: Some(108.),
                // OLC
                olc_handicap: Some(108.),
                // EASA.A.034, page 16
                max_takeoff_mass: Some(kg(525.)),
                // 28-18 manual, page 5.4
                stall_speed: Some(StallSpeed {
                    speed: kmh(83.),
                    mass: Some(kg(525.)),
                }),
                // 28-18 manual, page 5.7. The AS 34 Me is too heavy for the lower masses
                // in the diagram, because its empty mass is 390 kg (web page). The web page
                // gives a best glide ratio of 45 for 15 m, but no polar. The curve for the
                // ASW 28-18 has a best glide ratio of 43.
                ..base(Polar::from_points(
                    [
                        (kmh(110.), mps(0.74)),
                        (kmh(130.), mps(0.84)),
                        (kmh(170.), mps(1.33)),
                    ],
                    kg(525.),
                ))
            },
            PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                weglide_id: Some(505),
                // EASA.A.034, page 13
                wing_area: Some(m2(11.88)),
                // DMSt, page 2
                dmst_index: Some(114.),
                // OLC
                olc_handicap: Some(113.),
                // EASA.A.034, page 16
                max_takeoff_mass: Some(kg(575.)),
                // 28-18 manual, page 5.4
                stall_speed: Some(StallSpeed {
                    speed: kmh(85.),
                    mass: Some(kg(575.)),
                }),
                // Web page, diagram for 45 kg/m²
                ..base(Polar::from_points(
                    [
                        (kmh(100.), mps(0.61)),
                        (kmh(130.), mps(0.76)),
                        (kmh(170.), mps(1.32)),
                    ],
                    kg(45. * 11.88),
                ))
            },
        ],
        ..Preset::EMPTY
    }],
};
