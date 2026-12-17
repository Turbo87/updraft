use crate::units::*;
use crate::{Drive, Engine, Family, Polar, Preset, PresetConfiguration, Seats, StallSpeed, Vne};

// Sources:
//
// - "Manufacturer website": Diana 3 and Diana 3 FES pages on the website avionic.pl,
//   December 2026
// - "Diagram": Polar diagram of the Diana 3 on the website dianagliders.de of the German
//   dealer, December 2026. It has curves for 407 and 600 kg, and names no document and
//   no edition.
// - "Dealer website": Diana 3 FES page on the website dianasailplanes-scandinavia.com,
//   December 2026
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-16, which has no page numbers
//
// No flight manual and no type certificate were available. EASA.A.451 covers only the
// SZD-56-1 and the SZD-56-2. No available source gives the other speed limits, the flap
// speeds, the water tanks, the center of gravity limits, or the arms.
//
// The Diana 4 ER is not in this family. It has another wing with an area of 10.2 m², and
// no polar was available.

/// The values that the Diana 3 and the Diana 3 FES share.
const CONFIGURATION: PresetConfiguration = PresetConfiguration {
    id: "default",
    // Manufacturer website
    wing_area: Some(m2(10.456)),
    // DMSt, page 2
    dmst_index: Some(122.),
    // OLC, which does not name the FES
    olc_handicap: Some(122.),
    // Manufacturer website. The Dealer website gives the same limits for the FES.
    max_takeoff_mass: Some(kg(600.)),
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: None,
        table: &[],
    }),
    // Manufacturer website, which gives no mass. The curve for 407 kg with flaps at L in
    // the Diagram starts at the same speed.
    stall_speed: Some(StallSpeed {
        speed: kmh(70.),
        mass: Some(kg(407.)),
    }),
    // Diagram, the best flap setting at each speed. The printed curve has a best glide
    // ratio of 55, and the Manufacturer website gives 54 to 55. The calculated curve has
    // 52, because its sink rate is about 6 % higher at 100 to 105 km/h.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.505)),
            (kmh(130.), mps(0.78)),
            (kmh(170.), mps(1.41)),
        ],
        kg(407.),
    ))
};

pub(crate) const FAMILY: Family = Family {
    name: "Diana 3",
    presets: &[
        Preset {
            id: "diana-3",
            name: "Diana 3",
            alternative_names: &["KKB 18KE", "Diana 3 KKB 18KE"],
            // Manufacturer website
            typical_empty_mass: Some(kg(306.)),
            seats: Some(Seats::One { arm: None }),
            engine: Some(Engine::None),
            configurations: &[PresetConfiguration {
                weglide_id: Some(594),
                ..CONFIGURATION
            }],
            ..Preset::EMPTY
        },
        // The Manufacturer website says that the FES keeps the aerodynamic properties of
        // the Diana 3.
        Preset {
            id: "diana-3-fes",
            name: "Diana 3 FES",
            alternative_names: &[],
            // Calculated: 306 kg for the Diana 3, and 45 to 60 kg for the FES
            // (Manufacturer website). The Dealer website gives 306 kg, which is the mass
            // without the FES.
            typical_empty_mass: Some(kg(360.)),
            seats: Some(Seats::One { arm: None }),
            // Manufacturer website, which calls the FES a self-sustainer
            engine: Some(Engine::Sustainer(Drive::Electric)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(595),
                ..CONFIGURATION
            }],
            ..Preset::EMPTY
        },
    ],
};
