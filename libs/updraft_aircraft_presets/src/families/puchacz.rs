use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Equipment, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
};

// Sources:
//
// - "Manual": Flight Manual SZD-50-3, issue 3, December 1985, with revision 2 of
//   September 1992, English edition
// - "German manual": Flight Manual SZD-50-3, issue IIb, April 1984, with the
//   changes up to November 1993, German edition
// - "EASA.A.312": Type certificate data sheet EASA.A.312, issue 01, March 2007
// - "LBA 342": German type certificate data sheet 342, issue 6, January 2004
// - "Johnson report": Richard H. Johnson and Sharon Smith, A Flight Test Evaluation
//   of the SZD-50-3 Puchacz 2-Place Sailplane, Soaring Magazine, April 1994
// - "Brochure": SZD-50-3 Puchacz, Allstar PZL Glider, September 2011, English edition
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The datum of all arms is the leading edge of the wing at the root rib.
//
// EASA.A.312 has two variants with the same name. One follows the OSTIV
// requirements, and the other one follows JAR-22. Their dimensions, speeds, maximum
// takeoff masses, and center of gravity limits are the same (pages A-2 and B-2), so
// they share one preset. The manual for the JAR-22 variant, issue I of May 1994, was
// not available.
//
// The prototypes SZD-50-1 and SZD-50-2 are missing, because no source gives their
// polar.

pub(crate) const FAMILY: Family = Family {
    name: "Puchacz",
    presets: &[Preset {
        id: "puchacz",
        name: "Puchacz",
        alternative_names: &["SZD-50-3 Puchacz", "SZD-50 Puchacz", "SZD-50-3", "SZD-50"],
        // Manual, pages 2-9 and 2-10, as the moments for a pilot of 85 kg without the
        // additional back pillow. With this pillow, the moments are -117 and -22 kgm.
        // The moments have no decimals, so the accuracy of the arms is about 6 mm. From
        // 55 to 110 kg, the arms are from -1273 to -1327 mm (front) and from -236 to
        // -136 mm (rear).
        seats: Some(Seats::Tandem {
            front_arm: Some(mm(-111. / 85. * 1000.)),
            rear_arm: Some(mm(-16. / 85. * 1000.)),
        }),
        // Manual, page 2-7, as the moment for 20 kg
        baggage_arm: Some(mm(10.8 / 20. * 1000.)),
        // Manual, page 2-7, as moments without decimals. The page also lists a
        // transceiver, which is fixed equipment (page 2-4a), and a snow ski of 11.5 kg
        // with a moment of -0.3 kgm.
        removable_equipment: &[
            Equipment {
                name: "Rear instrument panel",
                mass: kg(5.2),
                arm: Some(mm(-4. / 5.2 * 1000.)),
            },
            Equipment {
                name: "Oxygen equipment",
                mass: kg(18.5),
                arm: Some(mm(1. / 18.5 * 1000.)),
            },
        ],
        // Manual, page 2-7, as the moment of both weights. They are in front of the
        // front seat (page 4-4).
        trim_ballast: Some(TrimBallast {
            name: "Nose",
            max_mass: kg(12.6),
            piece_mass: Some(kg(6.3)),
            arm: Some(mm(-22. / 12.6 * 1000.)),
        }),
        // EASA.A.312, pages A-2 and B-2, describes no engine.
        engine: Some(Engine::None),
        typical_empty_mass: Some(kg(368.)),
        configurations: &[PresetConfiguration {
            id: "default",
            weglide_id: Some(300),
            // EASA.A.312, pages A-2 and B-2
            wing_area: Some(m2(18.16)),
            // DMSt, page 8
            dmst_index: Some(84.),
            // OLC
            olc_handicap: Some(84.),
            // Manual, page 2-3a/1385. The limit is 540 kg for inverted flight.
            max_takeoff_mass: Some(kg(570.)),
            // EASA.A.312, pages A-2 and B-2, describes no water tanks and no flaps.
            water_tanks: Some(&[]),
            flaps: Some(Flaps::None),
            // Manual, page 4-10
            stall_speed: Some(StallSpeed {
                speed: kt(38.8),
                mass: Some(kg(570.)),
            }),
            // German manual, page 43, which gives 90 to 100 km/h in smooth air. The
            // manual, page 4-15, gives the same speeds in knots.
            min_approach_speed: Some(kmh(90.)),
            // EASA.A.312, pages A-2 and B-2. The manual, page 2-1, gives the same speeds
            // in knots. The landing gear is fixed, so it has no maximum speed.
            vra: Some(kmh(160.)),
            va: Some(kmh(150.)),
            max_winch_launch_speed: Some(kmh(110.)),
            max_aerotow_speed: Some(kmh(150.)),
            // German manual, page 75. The manual gives only the speed at low altitude.
            vne: Some(Vne {
                speed: kmh(215.),
                constant_up_to: Some(meters(2000.)),
                table: const {
                    &[
                        (meters(3000.), kmh(204.)),
                        (meters(4000.), kmh(193.)),
                        (meters(5000.), kmh(183.)),
                        (meters(6000.), kmh(173.)),
                    ]
                },
            }),
            // German manual, page 7. The manual, page 2-1, gives the same speed in knots.
            max_airbrake_speed: Some(kmh(215.)),
            // Manual, page 2-4a, for normal flight. The forward limit is 133 mm for
            // inverted flight, and the range is 133 to 204 mm for flick rolls. LBA 342, page
            // 3, gives 133 mm for all flights.
            center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                CenterOfGravityRange {
                    forward: mm(92.),
                    aft: mm(333.),
                },
            )),
            // German manual, page 22. The manual, page 3-1, gives the same polar in knots.
            // The manuals give no mass. The measured polar in the Johnson report, figure
            // 2, is for 1166 lb, and its sink rates differ by about 3 % from this table. The
            // preset does not use the curve for 570 kg in the brochure, because its sink
            // rates above 140 km/h are much higher than the measured ones.
            ..PresetConfiguration::with_polar(Polar::from_points(
                [
                    (kmh(80.), mps(0.72)),
                    (kmh(120.), mps(1.33)),
                    (kmh(160.), mps(2.73)),
                ],
                lb(1166.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
