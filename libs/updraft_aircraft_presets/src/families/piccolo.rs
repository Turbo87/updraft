use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, Flaps, Fuel, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne,
};

// Sources:
//
// - "EASA.A.297": Type certificate data sheet EASA.A.297, issue 01, July 2022
// - "LBA 845": LBA data sheets 845 for the Piccolo, issue 5, and the Piccolo B, issue 2,
//   November 1993
// - "DAeC 61131": DAeC data sheet 61131, issue 4, March 2026, for the Piccolo with the
//   engine and the propeller of the Piccolo B as a microlight
// - "Brochure": Technoflug, Piccolo b, without a date
// - "1988 test": B. Pfendtner, Technoflug Piccolo, fliegermagazin, October 1988, pages 16
//   to 19, a test of the Piccolo with a table of technical data
// - "1999 test": J. Ewald, Piccolo b von Technoflug, fliegermagazin, November 1999, in the
//   edition on the former website of Technoflug
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// The datum of the center of gravity limits is the leading edge of the wing at the root rib.
//
// The flight manuals and the maintenance manuals were not available. No source gives the arms
// of the pilot, the baggage, and the fuel, or a VNE that decreases with altitude.
//
// The maximum speeds for a winch launch, an aerotow, and the landing gear are missing, because
// the aircraft has no tow hook (LBA 845, page 3 of both PDF files) and a fixed landing gear.
//
// The microlight has no preset, because it has the same limits as the Piccolo B (DAeC 61131,
// pages 1 and 2).

/// The values that both variants share. They have the same wing and the same speed limits.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    weglide_id: Some(245),
    // Brochure, page 2, and 1988 test, page 19
    wing_area: Some(m2(10.6)),
    // DMSt, page 6
    dmst_index: Some(68.),
    // OLC
    olc_handicap: Some(68.),
    // EASA.A.297, pages 5, 6, 9, and 10, and the brochure, page 2, describe no water tanks and
    // no flaps.
    water_tanks: Some(&[]),
    flaps: Some(Flaps::None),
    // Brochure, page 2, and 1988 test, page 19. Both give no mass. DAeC 61131, page 1, gives
    // 55 km/h for the microlight.
    stall_speed: Some(StallSpeed {
        speed: kmh(54.),
        mass: None,
    }),
    // EASA.A.297, pages 6 and 10
    vra: Some(kmh(128.)),
    va: Some(kmh(128.)),
    vne: Some(Vne {
        speed: kmh(170.),
        constant_up_to: None,
        table: &[],
    }),
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(290.),
        aft: mm(380.),
    })),
    // DAeC 61131, page 1. The only change from the Piccolo B to the microlight is a rescue
    // system (1999 test, page 1). The Piccolo has the same description of the airbrakes as the
    // Piccolo B (EASA.A.297, pages 5 and 9).
    max_airbrake_speed: Some(kmh(170.)),
    // No available source gives a curve or a table. The brochure, page 2, and the 1988 test,
    // page 19, give a best glide ratio of 23 at 78 km/h and a minimum sink rate of 0.9 m/s, for
    // which the 1988 test gives 65 km/h. This polar has a best glide ratio of 22.0 at 78 km/h
    // and a minimum sink rate of 0.91 m/s at 66 km/h. The text of the 1988 test estimates
    // 1.1 m/s at 70 km/h.
    //
    // The polar is for the maximum mass of the Piccolo B. The Piccolo uses it too, because it
    // has the same wing.
    ..PresetConfiguration::with_polar(Polar::from_coefficients((5.57, -7.4, 3.37), kg(297.)))
};

/// The values of the aircraft that both variants share.
const AIRCRAFT: Preset = Preset {
    // EASA.A.297, pages 6 and 10
    seats: Some(Seats::One { arm: None }),
    // EASA.A.297, pages 4, 5, 8, and 9
    engine: Some(Engine::SelfLaunch(Drive::Petrol)),
    ..Preset::EMPTY
};

const fn fuel(consumption_per_hour: f64) -> Option<Fuel> {
    Some(Fuel {
        // EASA.A.297, pages 6 and 10: total minus unusable fuel. A tank of 32 L is an option
        // (pages 7 and 11).
        capacity: Some(liters(22.5 - 1.5)),
        consumption_per_hour: Some(liters(consumption_per_hour)),
        arm: None,
    })
}

pub(crate) const FAMILY: Family = Family {
    name: "Piccolo",
    presets: &[
        Preset {
            id: "piccolo",
            name: "Piccolo",
            alternative_names: &["Piccolo A", "Technoflug Piccolo", "Technoflug Piccolo A"],
            // 1988 test, page 19, at full throttle. It is 5.7 L/h at 120 km/h.
            fuel: fuel(8.),
            typical_empty_mass: Some(kg(180.)),
            configurations: &[PresetConfiguration {
                // EASA.A.297, page 6. Technical note 845/1 permits 297 kg as an option (page 7).
                max_takeoff_mass: Some(kg(285.)),
                // 1988 test, page 19. The airspeed indicator has a mark at this speed.
                min_approach_speed: Some(kmh(70.)),
                ..BASE
            }],
            ..AIRCRAFT
        },
        Preset {
            id: "piccolo-b",
            name: "Piccolo B",
            alternative_names: &["Piccolo", "Technoflug Piccolo", "Technoflug Piccolo B"],
            // Brochure, page 2, at the maximum continuous engine speed. It is 5.6 L/h at
            // 120 km/h.
            fuel: fuel(8.1),
            typical_empty_mass: Some(kg(180.)),
            configurations: &[PresetConfiguration {
                // EASA.A.297, page 10
                max_takeoff_mass: Some(kg(297.)),
                // 1999 test, page 2. This is the recommendation of the test pilot, and the
                // source of the 70 km/h for the Piccolo does not cover this variant.
                min_approach_speed: Some(kmh(80.)),
                ..BASE
            }],
            ..AIRCRAFT
        },
    ],
};
