use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Polar,
    Preset, PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "FES manual": Flight Manual LAK-17B FES mini, document LAK-17B-FES-mini-AFM-00-02,
//   issue 2, revision 2, February 2024
// - "A FES manual": Flight Manual LAK-17A FES, document LAK-17A-FES-AFM-01-00,
//   revision 1.0, February 2026
// - "EASA.A.083": Type certificate data sheet EASA.A.083, issue 12, March 2026
// - "Web page": miniLAK, product page of the manufacturer, retrieved on 2026-12-17
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The certificate calls the variants LAK-17A mini and LAK-17B FES mini. No manual of
// the LAK-17A mini was available. Both have the same span, wing area, mass, speeds,
// and center of gravity limits (EASA.A.083, pages 19 to 21, 24, and 25). The FES manual
// also covers the flight with the motor and the FES batteries removed. The miniLAK
// therefore uses the values of the FES manual.
//
// All arms have the same datum: the leading edge of the wing at the root rib.

/// The values that both variants share. The page numbers are valid for the FES
/// manual.
const CONFIGURATION: PresetConfiguration = PresetConfiguration {
    id: "default",
    // Page 1-5, and EASA.A.083, page 24
    wing_area: Some(m2(8.41)),
    // DMSt, page 5
    dmst_index: Some(103.),
    // OLC
    olc_handicap: Some(103.),
    // Page 2-6, and EASA.A.083, page 25
    max_takeoff_mass: Some(kg(350.)),
    // Page 6-5 (capacities), and page 4-19 (the upper end of the range from 3 to 4
    // minutes for the wing tanks, and the time for the tail tank). The wing tanks are an
    // option (page 1-3). The miniLAK FES can fly with water only when the motor and the
    // FES batteries are removed (page 2-6).
    water_tanks: Some(&[
        WaterTank {
            name: "Wing",
            capacity: liters(82.),
            dump_time: Some(seconds(240)),
            arm: None,
        },
        // The arm comes from the A FES manual, page 6-6. Both aircraft have the same
        // capacity of this tank and the same length of the fuselage (page 1-4 of the A FES
        // manual, and pages 1-4 and 1-5 of the FES manual).
        WaterTank {
            name: "Tail",
            capacity: liters(8.),
            dump_time: Some(seconds(90)),
            arm: Some(mm(4003.)),
        },
    ]),
    // Page 5-3, flap L without water, motor, and FES batteries. The manual does not give
    // the mass. With the motor, the speed is 83 km/h for 350 kg.
    stall_speed: Some(StallSpeed {
        speed: kmh(80.),
        mass: None,
    }),
    // Pages 2-2 and 2-3, and EASA.A.083, page 25
    vra: Some(kmh(170.)),
    va: Some(kmh(170.)),
    max_winch_launch_speed: Some(kmh(140.)),
    max_aerotow_speed: Some(kmh(160.)),
    max_landing_gear_speed: Some(kmh(170.)),
    // Page 2-2. The manual gives steps, and each speed is the limit up to its altitude.
    vne: Some(Vne {
        speed: kmh(230.),
        constant_up_to: Some(meters(4000.)),
        table: &[
            (meters(5000.), kmh(220.)),
            (meters(6000.), kmh(210.)),
            (meters(8000.), kmh(195.)),
            (meters(10000.), kmh(170.)),
        ],
    }),
    // Page 2-7, as the speed for the load factors with extended airbrakes
    max_airbrake_speed: Some(kmh(230.)),
    // Page 2-3 (maximum speeds) and page 4-12 (ranges without water, motor, and FES
    // batteries)
    flaps: Some(Flaps::Settings {
        reference_mass: None,
        settings: &[
            flap_setting("-1", None, 230.),
            flap_setting("0", Some(140.), 230.),
            flap_setting("+1", Some(110.), 170.),
            flap_setting("+2", Some(100.), 170.),
            flap_setting("L", Some(80.), 170.),
        ],
    }),
    // Page 2-7, and EASA.A.083, page 25
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(182.),
        aft: mm(305.),
    })),
    // Page 5-4, for the lowest wing loading. It is also the minimum wing loading of the
    // miniLAK FES (page 1-5).
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.585)),
            (kmh(130.), mps(1.07)),
            (kmh(170.), mps(2.01)),
        ],
        kg(32.9 * 8.41),
    ))
};

const fn flap_setting(
    name: &'static str,
    switch_speed: Option<f64>,
    max_speed: f64,
) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: match switch_speed {
            Some(speed) => Some(kmh(speed)),
            None => None,
        },
        max_speed: Some(kmh(max_speed)),
    }
}

/// The loading of both variants.
///
/// The fin battery is not in the preset, because it must always be in the aircraft
/// (FES manual, page 2-12). The FES batteries are also not in the preset, because a
/// flight without them needs dummy boxes, or a weight of 3 kg in the fin when the
/// motor is also removed (FES manual, page 2-8).
const LOADING: Preset = Preset {
    // The arm depends on the position of the seat: -520 mm at the rear and -670 mm at
    // the front (A FES manual, page 6-6).
    seats: Some(Seats::One { arm: None }),
    // A FES manual, page 6-6. Both aircraft have the same length of the fuselage.
    baggage_arm: Some(mm(150.)),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "miniLAK",
    presets: &[
        // The approach speed is empty, because the speed in the FES manual is valid for
        // the higher mass with the motor.
        Preset {
            id: "mini-lak",
            name: "miniLAK",
            alternative_names: &["LAK-17A mini", "LAK-17 mini", "LAK-13.5m"],
            // Web page
            typical_empty_mass: Some(kg(163.)),
            engine: Some(Engine::None),
            configurations: &[PresetConfiguration {
                weglide_id: Some(532),
                ..CONFIGURATION
            }],
            ..LOADING
        },
        Preset {
            id: "mini-lak-fes",
            name: "miniLAK FES",
            alternative_names: &[
                "LAK-17B FES mini",
                "LAK-17B mini FES",
                "LAK-17 mini FES",
                "LAK-13.5m FES",
            ],
            // FES manual, page 1-3
            engine: Some(Engine::SelfLaunch(Drive::Electric)),
            typical_empty_mass: Some(kg(213.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(255),
                // FES manual, page 2-4
                min_approach_speed: Some(kmh(95.)),
                ..CONFIGURATION
            }],
            ..LOADING
        },
    ],
};
