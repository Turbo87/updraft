use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne,
};

// Sources:
//
// - "Ka 6 manual": Flug- und Betriebshandbuch Ka 6, 21 November 1961, for all
//   variants except the Ka 6 E
// - "LBA 205 CR": German type certificate data sheet 205, variant Ka 6 CR, issue
//   14, November 1996. The data sheets of the Ka 6 B, BR, and C (issue 14) have
//   the same values.
// - "LBA 205 E": German type certificate data sheet 205, variant Ka 6 E, issue 15,
//   May 1998
// - "CR brochure": Schleicher Ka 6 CR, Alexander Schleicher, without a date
// - "E brochure": Schleicher K 6 E, Alexander Schleicher, without a date
// - "BGA CR sheet": BGA glider data sheet Ka 6, BR & CR, July 2003
// - "BGA E sheet": BGA glider data sheet Ka 6E, January 2002
// - "CR web page": Ka 6 CR, Alexander Schleicher, retrieved on 2026-12-17
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The flight manual of the Ka 6 E, May 1965, was not available. The British
// Gliding Association (BGA) made its data sheets from the manuals. Most of
// their speeds differ from the type certificate, so the presets use them only
// for the arm of the pilot.
//
// All arms have the same datum: the leading edge of the wing at rib 3.
//
// These variants are missing:
//
// - The Ka 6 BR-Pe and the Ka 6 CR-Pe have an all-moving tailplane and a
//   V<sub>NE</sub> of only 180 km/h (Ka 6 manual, page 3). The type certificate
//   permits only 13 aircraft.
// - The Ka 6 with 14.4 m and the Ka 6/0 with 14 m have no polar for their span.
// - The Ka 6 B-S is a single aircraft with other airfoils (German type certificate
//   data sheet 205a, January 1963) and no known polar.

/// The values that all variants share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        // CR brochure and E brochure, page 3
        wing_area: Some(m2(12.4)),
        // Ka 6 manual, page 3, and LBA 205 E, page 3
        max_takeoff_mass: Some(kg(300.)),
        vra: Some(kmh(140.)),
        max_winch_launch_speed: Some(kmh(100.)),
        max_aerotow_speed: Some(kmh(140.)),
        // The same pages. They do not give an altitude.
        vne: Some(Vne {
            speed: kmh(200.),
            constant_up_to: None,
            table: &[],
        }),
        // LBA 205 CR and LBA 205 E, page 3
        va: Some(kmh(140.)),
        // The Ka 6 manual and the brochures describe no water tanks and no flaps.
        water_tanks: Some(&[]),
        flaps: Some(Flaps::None),
        ..PresetConfiguration::with_polar(polar)
    }
}

const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

pub(crate) const FAMILY: Family = Family {
    name: "Ka 6",
    presets: &[
        // The Ka 6 B, BR, C, and CR have the same wing and the same limits. The B and
        // the C have a skid, and the BR and the CR have a wheel. The C and the CR have
        // other wing fittings (data sheets LBA 205, page 3).
        Preset {
            id: "ka-6-cr",
            name: "Ka 6 CR",
            alternative_names: &["Ka 6", "Ka 6 B", "Ka 6 BR", "Ka 6 C", "K 6", "K 6 CR"],
            // CR web page
            typical_empty_mass: Some(kg(185.)),
            // BGA CR sheet
            seats: Some(Seats::One {
                arm: Some(mm(-520.)),
            }),
            engine: Some(Engine::None),
            configurations: &[PresetConfiguration {
                weglide_id: Some(224),
                // DMSt, page 6
                dmst_index: Some(82.),
                // OLC
                olc_handicap: Some(82.),
                // Ka 6 manual, page 6. This is the equivalent airspeed. The airspeed
                // indicator shows about 62 km/h with a pitot tube in the nose (page 5).
                stall_speed: Some(StallSpeed {
                    speed: kmh(58.),
                    mass: Some(kg(260.)),
                }),
                // Ka 6 manual, page 7, which gives a range from 80 to 90 km/h
                min_approach_speed: Some(kmh(80.)),
                // Ka 6 manual, page 4
                center_of_gravity_limits: center_of_gravity_limits(175., 352.),
                // CR brochure, page 3. The sink rates come from the printed glide ratios.
                ..base(Polar::from_points(
                    [
                        (kmh(80.), mps(80. / 3.6 / 30.6)),
                        (kmh(120.), mps(120. / 3.6 / 21.7)),
                        (kmh(150.), mps(150. / 3.6 / 15.4)),
                    ],
                    kg(260.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "ka-6-e",
            name: "Ka 6 E",
            alternative_names: &["K 6 E"],
            // BGA E sheet
            seats: Some(Seats::One {
                arm: Some(mm(-424.)),
            }),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(190.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(211),
                // DMSt, page 6
                dmst_index: Some(85.),
                // OLC
                olc_handicap: Some(85.),
                // E brochure, page 3, polar diagram. The table on the same page gives
                // 59 km/h without a mass.
                stall_speed: Some(StallSpeed {
                    speed: kmh(60.),
                    mass: Some(kg(290.)),
                }),
                // LBA 205 E, page 3
                center_of_gravity_limits: center_of_gravity_limits(180., 383.),
                // E brochure, page 3
                ..base(Polar::from_points(
                    [
                        (kmh(80.), mps(0.67)),
                        (kmh(120.), mps(1.36)),
                        (kmh(150.), mps(2.40)),
                    ],
                    kg(290.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
