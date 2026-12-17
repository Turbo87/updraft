use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne,
};

// Sources:
//
// - "Manual": Flight and Service Manual Club Libelle 205, October 1974, English edition
// - "TN": technical notes of Glasfaser-Flugzeug-Service for the Club Libelle
// - "EASA.A.241": Type certificate data sheet EASA.A.241, issue 06, October 2025
// - "G12EU": FAA type certificate data sheet G12EU for the Club Libelle 205, revision 5,
//   September 1975
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-14, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing, 425 mm from the center
// line (manual, page 44, and EASA.A.241, page 47).
//
// The winglets of TN 205-21 and TN 205-28 are optional. There is no configuration for
// them, because no source gives a polar, and the DMSt list and WeGlide do not have them.
// EASA.A.241, page 47, permits both types of winglets without other limits.

pub(crate) const FAMILY: Family = Family {
    name: "Club Libelle",
    presets: &[Preset {
        id: "h-205-club-libelle",
        name: "Club Libelle",
        alternative_names: &[
            "Club Libelle 205",
            "Club Libelle H 205",
            "H 205 Club Libelle",
            "H 205 Libelle",
            "H 205",
            "Libelle Club",
        ],
        // G12EU, page 3, for the most aft position of a pilot of 143 lb. The arm is
        // -14.65 in for 243 lb.
        seats: Some(Seats::One {
            arm: Some(mm(-17.65 * 25.4)),
        }),
        engine: Some(Engine::None),
        typical_empty_mass: Some(kg(200.)),
        configurations: &[PresetConfiguration {
            id: "default",
            weglide_id: Some(154),
            // Manual, page 7
            wing_area: Some(m2(9.8)),
            // DMSt, page 5
            dmst_index: Some(96.),
            // OLC
            olc_handicap: Some(96.),
            // Manual, page 13
            max_takeoff_mass: Some(kg(350.)),
            // The manual and EASA.A.241, pages 46 and 47, describe no water tanks and no
            // flaps. The landing gear is fixed (manual, page 6).
            water_tanks: Some(&[]),
            flaps: Some(Flaps::None),
            // Manual, page 27. The speed is 70 km/h at 350 kg.
            stall_speed: Some(StallSpeed {
                speed: kmh(65.),
                mass: Some(kg(300.)),
            }),
            // Manual, page 30. The speed is valid for about 300 kg. The manual gives no
            // approach speed for a higher mass.
            min_approach_speed: Some(kmh(70.)),
            // EASA.A.241, page 46. The manual, page 12, gives the same speed for very strong
            // turbulence.
            vra: Some(kmh(150.)),
            // Manual, page 10
            va: Some(kmh(150.)),
            max_winch_launch_speed: Some(kmh(120.)),
            max_aerotow_speed: Some(kmh(135.)),
            // Manual, page 10. A constant true airspeed above 3000 m gives speeds that are up
            // to 6 km/h lower than the table.
            vne: Some(Vne {
                speed: kmh(200.),
                constant_up_to: Some(meters(3000.)),
                table: const {
                    &[
                        (meters(4000.), kmh(196.)),
                        (meters(5000.), kmh(186.)),
                        (meters(6000.), kmh(176.)),
                        (meters(7000.), kmh(166.)),
                        (meters(8000.), kmh(157.)),
                        (meters(9000.), kmh(148.)),
                        (meters(10000.), kmh(139.)),
                        (meters(12000.), kmh(122.)),
                    ]
                },
            }),
            // Manual, page 27
            max_airbrake_speed: Some(kmh(200.)),
            // Manual, page 13
            center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                CenterOfGravityRange {
                    forward: mm(256.),
                    aft: mm(380.),
                },
            )),
            // Manual, page 46. The table is a calculation and not a measurement. It also has
            // the sink rates for 330 kg. The preset uses 300 kg, because the approach speed is
            // valid only for this mass.
            ..PresetConfiguration::with_polar(Polar::from_points(
                [
                    (kmh(90.), mps(0.72)),
                    (kmh(131.), mps(1.43)),
                    (kmh(168.), mps(2.63)),
                ],
                kg(300.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
