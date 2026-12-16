use crate::units::*;
use crate::{
    Drive, Engine, Family, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, WaterTank,
};

// Sources:
//
// - "Brochure": Antares 23E and 23T, Lange Aviation, German edition, March 2019
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-14, which has no page numbers
//
// No manual was available, and the type certificate of the Antares 20E (EASA.A.092,
// issue 05, November 2026) does not cover the Antares 23. The sources do not give the
// speed limits, the flap settings, the limits of the center of gravity, the loading
// arms, and the dump time.

/// The values that both variants share.
///
/// The brochure has no polar, so this is the one of the previous built-in list for the
/// 23E. Both variants have the same wing, so they use the same polar. It has a best
/// glide ratio of 60 at 143 km/h with the maximum takeoff mass, and the brochure, page
/// 3, gives 60 at 148 km/h. The calculated minimum sink rate is 0.48 m/s for the 23E at
/// 595 kg and 0.44 m/s for the 23T at 505 kg. The brochure, page 2, gives 0.47 and 0.40
/// m/s.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    // Brochure, page 2
    wing_area: Some(m2(14.75)),
    max_takeoff_mass: Some(kg(850.)),
    // DMSt, page 1
    dmst_index: Some(126.),
    // OLC
    olc_handicap: Some(124.),
    ..PresetConfiguration::with_polar(Polar::from_coefficients((0.74, -1.26, 1.), kg(560.)))
};

/// Brochure, page 2. The wings have 10 or 12 tanks. The 353 L of the 23T are the total
/// of the competition version with 12 wing tanks and a tank in the fin (page 3). The
/// system coordinates the dumping of all tanks, so they are one tank.
const fn water_tanks(capacity: f64) -> [WaterTank; 1] {
    [WaterTank {
        name: "Wing",
        capacity: liters(capacity),
        dump_time: None,
        arm: None,
    }]
}

/// Brochure, page 2, without the flap setting. The mass is the empty mass from the
/// same table plus 70 kg for the pilot and the parachute.
const fn stall_speed(speed: f64, empty_mass: f64) -> Option<StallSpeed> {
    Some(StallSpeed {
        speed: kmh(speed),
        mass: Some(kg(empty_mass + 70.)),
    })
}

const SEATS: Option<Seats> = Some(Seats::One { arm: None });

pub(crate) const FAMILY: Family = Family {
    name: "Antares 23",
    presets: &[
        Preset {
            id: "antares-23e",
            name: "Antares 23E",
            seats: SEATS,
            // Brochure, pages 2 and 4
            engine: Some(Engine::SelfLaunch(Drive::Electric)),
            typical_empty_mass: Some(kg(510.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(389),
                water_tanks: Some(&water_tanks(247.)),
                stall_speed: stall_speed(71., 525.),
                ..BASE
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "antares-23t",
            name: "Antares 23T",
            seats: SEATS,
            // Brochure, pages 2 and 4
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            // Brochure, page 3: a full tank is sufficient for one hour at full power.
            // It does not give the unusable fuel.
            fuel: Some(Fuel {
                capacity: Some(liters(16.)),
                consumption_per_hour: Some(liters(16.)),
                arm: None,
            }),
            typical_empty_mass: Some(kg(510.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(390),
                water_tanks: Some(&water_tanks(353.)),
                stall_speed: stall_speed(65., 435.),
                ..BASE
            }],
            ..Preset::EMPTY
        },
    ],
};
