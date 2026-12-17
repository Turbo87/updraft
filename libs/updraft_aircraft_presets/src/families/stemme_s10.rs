use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
};

// Sources:
//
// - "S10 manual": Flight Manual STEMME S10, October 1990, amendment 8, January
//   2014, FAA edition
// - "EASA S10 manual": the English EASA edition of the same amendment
// - "S10-V manual": Flight Manual STEMME S10-V, September 1994, amendment 7,
//   January 2014, English EASA edition
// - "S10-VT manual": Flight Manual STEMME S10-VT, September 1997, amendment 9,
//   April 2022, English EASA edition
// - "S10 maintenance manual": Maintenance Manual STEMME S10, October 1990,
//   amendment 19, January 2014
// - "S10-V maintenance manual": Maintenance Manual STEMME S10-V, September 1994,
//   amendment 22, October 2024
// - "S10-VT maintenance manual": Maintenance Manual STEMME S10-VT, July 2023,
//   amendment 3, October 2025
// - "Winglet supplement": Flight Manual Supplement A36-10-023-E, October 1997
// - "EASA.A.054": Type certificate data sheet EASA.A.054, issue 08, December 2025
// - "G58EU": FAA type certificate data sheet G58EU, revision 4, July 2024, for the
//   S10 and the S10-V
// - "G06CE": FAA type certificate data sheet G06CE, revision 6, March 2025, for the
//   S10-VT
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The datum of all sources is the leading edge of the inner wing, with a wedge of
// 1000:84 on the tail boom horizontal. G58EU and G06CE give the arms behind the
// datum with a negative sign.
//
// Optional winglets have no configuration, because the DMSt list, the OLC list,
// and WeGlide do not distinguish them. They do not change the span and the limits
// (winglet supplement, pages 2, 3, and 7).
//
// The S12 is on the same type certificate, but it has another wing and its own
// family.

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

/// The speed for flap L with retracted airbrakes and a stopped engine.
const fn stall_speed(speed: f64) -> Option<StallSpeed> {
    Some(StallSpeed {
        speed: kmh(speed),
        mass: Some(kg(850.)),
    })
}

/// The values that all variants share. They have the same wing and the same
/// limits (EASA.A.054, pages 5, 6, 10, 11, and 14 to 16).
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    // S10 manual, page 7, S10-V manual, page 1-2, and S10-VT manual, page 1-4
    wing_area: Some(m2(18.74)),
    // DMSt, page 1. The list does not name the S10-V, which is an S10 with another
    // propeller.
    dmst_index: Some(110.),
    // OLC, which does not name the S10-V either
    olc_handicap: Some(110.),
    // S10 manual, page 13, S10-V manual, page 2-4, and S10-VT manual, page 2-6
    max_takeoff_mass: Some(kg(850.)),
    // EASA.A.054, pages 4 to 6, 9 to 11, and 14 to 16, describes no water tanks.
    water_tanks: Some(&[]),
    // S10 manual and S10-V manual: page 34 and page 5-2
    stall_speed: stall_speed(77.),
    // S10 manual, page 11, S10-V manual, page 2-2, and S10-VT manual, page 2-2
    min_approach_speed: Some(kmh(110.)),
    // S10 manual, page 11, S10-V manual, page 2-1, and S10-VT manual, page 2-1.
    // The maximum speeds for a winch launch and an aerotow are missing, because the
    // aircraft has no launching hooks (EASA.A.054, pages 5, 10, and 15).
    vra: Some(kmh(180.)),
    va: Some(kmh(180.)),
    max_landing_gear_speed: Some(kmh(140.)),
    // S10 manual, page 31, S10-V manual, page 4-10, and S10-VT manual, page 4-22.
    // G58EU, page 1, confirms the table for the S10. The placard in the S10 manual,
    // page 15, has lower speeds, for example 220 km/h instead of 244 km/h at 4000 m.
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: Some(meters(2000.)),
        table: &[],
    }),
    // S10-V manual, page 4-11, and S10-VT manual, page 4-15. The S10 has the same
    // airbrakes.
    max_airbrake_speed: Some(kmh(270.)),
    // S10-VT manual, page 5-13 (switch speeds for 45 kg/m²). The maximum speeds are
    // on the same pages as V_RA. EASA.A.054, pages 6, 11, and 15, gives them for the
    // negative settings and 0.
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(850.)),
        settings: &[
            flap("-10", Some(185.), 270.),
            flap("-5", Some(140.), 270.),
            flap("0", Some(110.), 270.),
            flap("+5", Some(95.), 180.),
            flap("+10", None, 180.),
            flap("L", None, 140.),
        ],
    }),
    // S10 manual, page 13, S10-V manual, page 2-4, and S10-VT manual, page 2-6
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(254.),
        aft: mm(420.),
    })),
    // EASA S10 manual, page 36, S10-V manual, page 5-5, and S10-VT manual, page
    // 5-13, contain the same curves for 700 and 850 kg. At 850 kg, the calculated
    // polar is also close to the printed curve.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.5)),
            (kmh(130.), mps(0.83)),
            (kmh(170.), mps(1.53)),
        ],
        kg(700.),
    ))
};

/// The loading that all variants share. No source gives the arm of the trim
/// ballast.
const LOADING: Preset = Preset {
    // S10-V maintenance manual and S10-VT maintenance manual, page 6-3: the
    // rearmost position of the pilot. The S10 has the same limits for the empty
    // aircraft at a minimum load of 70 kg (S10 maintenance manual, page 10 and
    // figure 6.3.b). G58EU, pages 2 and 3, and G06CE, page 2, give -597 mm without
    // the position of the seat.
    seats: Some(Seats::SideBySide {
        arm: Some(mm(-545.)),
    }),
    // G58EU, pages 2 and 3, and G06CE, page 2
    baggage_arm: Some(mm(93.)),
    // S10 manual, page 39, S10-V manual, page 6-1, and S10-VT manual, page 6-2
    // (piece), and S10-V maintenance manual, page 6-3, and S10-VT maintenance
    // manual, page 6-6 (two pieces). The weights are at the right rudder pedals, in
    // the foremost position. An aircraft with a minimum load of more than 70 kg can
    // need more of them.
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(2. * 3.),
        piece_mass: Some(kg(3.)),
        arm: None,
    }),
    // EASA.A.054, pages 4, 5, 9, 10, 14, and 15
    engine: Some(Engine::SelfLaunch(Drive::Petrol)),
    ..Preset::EMPTY
};

/// S10 manual, page 14, S10-V manual, page 2-5, and S10-VT manual, page 2-3: total
/// minus unusable fuel. Two tanks of 60 L are an option (EASA.A.054, pages 5, 10,
/// and 15).
const fn fuel(consumption_per_hour: f64) -> Option<Fuel> {
    Some(Fuel {
        capacity: Some(liters(2. * 45. - 3.)),
        consumption_per_hour: Some(liters(consumption_per_hour)),
        // G58EU, pages 2 and 3, and G06CE, page 2
        arm: Some(mm(265.)),
    })
}

pub(crate) const FAMILY: Family = Family {
    name: "Stemme S10",
    presets: &[
        Preset {
            id: "stemme-s10",
            name: "Stemme S10",
            alternative_names: &["S10"],
            // S10 maintenance manual, page 10
            typical_empty_mass: Some(kg(640.)),
            // S10 manual, page 36, at the maximum continuous engine speed. The German
            // edition, page 36, gives 20.5 L/h, but its table is for the variable
            // pitch propeller of the S10-V.
            fuel: fuel(15.),
            configurations: &[PresetConfiguration {
                weglide_id: Some(443),
                ..BASE
            }],
            ..LOADING
        },
        // This preset also covers the S10-V with the fixed pitch propeller 10AP-F,
        // which has the same limits (S10-V manual, pages 2-3a to 2-5a).
        Preset {
            id: "stemme-s10-v",
            name: "Stemme S10-V",
            alternative_names: &["S10-V"],
            // S10-V maintenance manual, page 2-2
            typical_empty_mass: Some(kg(640.)),
            // S10-V maintenance manual, page 6-3: 10 L for 30 minutes at maximum
            // continuous power
            fuel: fuel(10. * 60. / 30.),
            configurations: &[PresetConfiguration {
                weglide_id: Some(443),
                ..BASE
            }],
            ..LOADING
        },
        Preset {
            id: "stemme-s10-vt",
            name: "Stemme S10-VT",
            alternative_names: &["S10-VT"],
            // S10-VT manual, page 1-5, at maximum continuous power. It is 33 L/h at
            // takeoff power and 20.4 L/h at 75 % power.
            fuel: fuel(27.2),
            typical_empty_mass: Some(kg(645.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(444),
                // S10-VT manual, page 5-3, with the center of gravity at the front.
                // The table gives only 78 km/h with extended airbrakes and landing
                // gear.
                stall_speed: stall_speed(81.),
                ..BASE
            }],
            ..LOADING
        },
    ],
};
