use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
};

// Sources:
//
// - "LBA 216": German type certificate data sheet 216, issue 9, April 1974
// - "German manual": Flug- und Betriebshandbuch K 8, 15 November 1961
// - "English manual": Operating Instructions for the Sailplane Schleicher K 8 and
//   K 8 B, with the amendments up to May 2010. Its speeds and masses are rounded
//   values in mph and pounds.
// - "FAA 7G4": FAA type certificate data sheet 7G4, revision 3, January 1965, for
//   the K 8 and the K 8 B
// - "Polar sheet": Geschwindigkeitspolare Schleicher K 8, R. Kaiser, 26 June 1958
// - "Brochure": Schleicher K 8 B, Alexander Schleicher, without a date
// - "BGA sheet": BGA glider data sheet Ka 8b, April 2009. The British Gliding
//   Association (BGA) made it from the manual. The preset uses it only for the arm
//   of the pilot, because no other available source gives it.
// - "Web page": K 8, K 8 B, K 8 C, Alexander Schleicher, retrieved on 2026-12-17
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at rib 1.
//
// The K 8, the K 8 B, and the K 8 C have the same wing area, masses, speeds, and
// center of gravity limits (LBA 216). The K 8 B has larger ailerons and another
// main fitting. The K 8 C has larger ailerons, other main bolts, another seat, metal
// airbrakes, and more plywood on the wing. Its flight manual of April 1974 was not
// available.
//
// A configuration for the open canopy of technical note 27 is missing, because no
// source gives its polar. The manual page 4a says only that the sink rate is higher.

pub(crate) const FAMILY: Family = Family {
    name: "Ka 8",
    presets: &[Preset {
        id: "ka-8",
        name: "Ka 8",
        alternative_names: &["Ka 8 B", "Ka 8 C", "K 8", "K 8 B", "K 8 C"],
        // Web page
        typical_empty_mass: Some(kg(191.)),
        // BGA sheet. The limits of the empty aircraft and the minimum mass of the pilot
        // in the German manual, pages 9 and 20, agree with this arm. The K 8 C can have
        // another arm, because it has another seat.
        seats: Some(Seats::One {
            arm: Some(mm(-380.)),
        }),
        // English manual, page 6b. The weight is at the foot board. It is standard on
        // aircraft since November 1975 and an option on older aircraft (technical note
        // 19). No available source gives an arm. A lead cushion of 10 or 15 kg on the
        // seat is another option (German manual, section 7a).
        trim_ballast: Some(TrimBallast {
            name: "Nose",
            max_mass: lb(17.),
            piece_mass: Some(lb(17.)),
            arm: None,
        }),
        engine: Some(Engine::None),
        configurations: &[PresetConfiguration {
            id: "default",
            weglide_id: Some(240),
            // Brochure, page 3. LBA 216, page 2, rounds it to 14.2 m².
            wing_area: Some(m2(14.15)),
            // DMSt, page 6
            dmst_index: Some(76.),
            // OLC
            olc_handicap: Some(76.),
            // German manual, page 6. This is the equivalent airspeed. The airspeed
            // indicator shows a higher speed (page 5).
            stall_speed: Some(StallSpeed {
                speed: kmh(52.),
                mass: Some(kg(270.)),
            }),
            // German manual, page 6, which gives a range from 70 to 80 km/h
            min_approach_speed: Some(kmh(70.)),
            // German manual, page 3, and LBA 216, page 2. They do not give an altitude for
            // VNE. The brochure gives 200 km/h for VNE.
            max_takeoff_mass: Some(kg(310.)),
            vra: Some(kmh(130.)),
            vne: Some(Vne {
                speed: kmh(190.),
                constant_up_to: None,
                table: &[],
            }),
            max_winch_launch_speed: Some(kmh(100.)),
            max_aerotow_speed: Some(kmh(130.)),
            // FAA 7G4, page 1, which gives 103 kt for the airbrakes and for VNE. No
            // available source gives this limit for the metal airbrakes of the K 8 C.
            max_airbrake_speed: Some(kmh(190.)),
            // The manuals describe no water tanks and no flaps. The landing gear is
            // fixed.
            water_tanks: Some(&[]),
            flaps: Some(Flaps::None),
            // German manual, page 3, and LBA 216, page 2. For the aft limit, FAA 7G4 gives
            // 395 mm with a datum at rib 3, and the BGA sheet gives 390 mm. The English
            // manual, page 16, gives 7 and 14 in, but these values do not agree with the
            // limits of the empty aircraft in the German manual, page 9.
            center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                CenterOfGravityRange {
                    forward: mm(247.),
                    aft: mm(420.),
                },
            )),
            // Polar sheet, points with the label "Messung DFS" (measurement of the DFS),
            // which end at 140 km/h. The curve for 280 kg on the sheet and in the brochure
            // is more optimistic, with a best glide ratio of 27 instead of 25.
            ..PresetConfiguration::with_polar(Polar::from_points(
                [
                    (kmh(70.), mps(0.79)),
                    (kmh(100.), mps(1.36)),
                    (kmh(130.), mps(2.61)),
                ],
                kg(297.7),
            ))
        }],
        ..Preset::EMPTY
    }],
};
