use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "EASA.A.512": Type certificate data sheet EASA.A.512, issue 04, May 2025
// - "EB 28 web page" and "EB 28 edition web page": product pages of the variants, Binder
//   Motorenbau, retrieved on 2026-12-14
// - "EB 28 web page of 2009": the copy from 2009-10-11 of the EB 28 web page on
//   web.archive.org
// - "Engine web page": product page of the engine Solo 2625 02, Binder Motorenbau,
//   retrieved on 2026-12-14
// - "aerokurier 2007": test of the EB 28 in aerokurier 11/2007, published on the website
//   of Binder Motorenbau
// - "aerokurier 2009": test of the EB 28 edition in aerokurier 9/2009, published on the
//   website of Binder Motorenbau
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-14, which has no page numbers
//
// No flight manual or maintenance manual of the variants was available. The sources do
// not give the arms, the dump times, the switch speeds of the flaps, the approach speed,
// and the maximum airbrake speed.
//
// Both variants also have a water tank in the fin (EASA.A.512, pages 5 and 11). It is
// missing, because no source gives its capacity.
//
// The EB 28 edition with the serial number 901 has the name "EB28 edition XB". It has no
// preset, because it is a single aircraft. Instead of the wing tanks for fuel, it has a
// fuel tank of 15 L in the fin. Aerotows and winch launches are not permitted
// (EASA.A.512, page 15).
//
// The ASH 25 EB 28 belongs to the family ASH 25 and has another wing than the EB 28. It
// has no preset, because no available source gives its polar.

const fn flap(name: &'static str, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: Some(kmh(max_speed)),
    }
}

/// The values that both variants share with all spans.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // EASA.A.512, page 6 for the EB 28 and page 12 for the EB 28 edition
        vra: Some(kmh(180.)),
        va: Some(kmh(180.)),
        // The certificate does not say how the speed decreases with altitude.
        vne: Some(Vne {
            speed: kmh(275.),
            constant_up_to: None,
            table: &[],
        }),
        // Only with the optional tow hook in front of the landing gear
        max_winch_launch_speed: Some(kmh(140.)),
        max_aerotow_speed: Some(kmh(180.)),
        max_landing_gear_speed: Some(kmh(180.)),
        // The limit of the settings -2, -1, and 0 is lower than VNE.
        flaps: Some(Flaps::Settings {
            reference_mass: None,
            settings: const {
                &[
                    flap("-2", 270.),
                    flap("-1", 270.),
                    flap("0", 270.),
                    flap("+1", 180.),
                    flap("+2", 180.),
                    flap("L", 140.),
                ]
            },
        }),
        // EASA.A.512, page 7 for the EB 28 and page 13 for the EB 28 edition
        max_takeoff_mass: Some(kg(850.)),
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(230.),
            aft: mm(400.),
        })),
        // EB 28 web page of 2009 and EB 28 edition web page: outer wings. aerokurier 2007,
        // page 68, gives 2 × 60 L for the EB 28. The manufacturer has priority.
        water_tanks: Some(
            const {
                &[WaterTank {
                    name: "Wing",
                    capacity: liters(2. * 50.),
                    dump_time: None,
                    arm: None,
                }]
            },
        ),
        // DMSt, page 1
        dmst_index: Some(125.),
        // OLC. The list does not name the EB 28 edition.
        olc_handicap: Some(124.),
        ..PresetConfiguration::with_polar(polar)
    }
}

const fn edition(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        weglide_id: Some(581),
        ..base(polar)
    }
}

/// The minimum speed. The sources do not give the mass or the flap setting.
///
/// EB 28 web page and aerokurier 2007, page 69, for the EB 28. aerokurier 2009, page 87,
/// for the EB 28 edition with 28.3 m. The EB 28 edition web page gives the same speed, but
/// does not say if it is valid for both spans. The configuration with 25.3 m therefore has
/// no stall speed.
const STALL_SPEED: Option<StallSpeed> = Some(StallSpeed {
    speed: kmh(78.),
    mass: None,
});

/// The values that both variants share.
const PRESET: Preset = Preset {
    // EASA.A.512, pages 5 to 7 for the EB 28 and pages 11 to 13 for the EB 28 edition
    seats: Some(Seats::Tandem {
        front_arm: None,
        rear_arm: None,
    }),
    engine: Some(Engine::SelfLaunch(Drive::Petrol)),
    fuel: Some(Fuel {
        // Fuselage tank minus unusable fuel, without the two removable wing tanks of 18 L
        // each
        capacity: Some(liters(19.5 - 1.25)),
        // Engine web page. The pages of the other versions of the Solo 2625 02 give the
        // same value.
        consumption_per_hour: Some(liters(24.5)),
        arm: None,
    }),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "EB 28",
    presets: &[
        Preset {
            id: "eb-28",
            name: "EB 28",
            typical_empty_mass: Some(kg(570.)),
            configurations: &[PresetConfiguration {
                id: "28m",
                name: Some("28 m"),
                weglide_id: Some(378),
                // EASA.A.512, page 5
                wing_area: Some(m2(16.8)),
                stall_speed: STALL_SPEED,
                // aerokurier 2007, page 69, calculated polar. The caption gives 700 kg and
                // 40 kg/m² for this curve, but 40 kg/m² is 672 kg. The distance to the curve
                // for 850 kg agrees with 700 kg.
                ..base(Polar::from_points(
                    [
                        (kmh(90.), mps(0.41)),
                        (kmh(130.), mps(0.79)),
                        (kmh(170.), mps(1.45)),
                    ],
                    kg(700.),
                ))
            }],
            ..PRESET
        },
        // aerokurier 2009, page 87, only repeats the polar of the EB 28, and says that the
        // EB 28 edition is better at high speeds with the same wing loading.
        Preset {
            id: "eb-28-edition",
            name: "EB 28 edition",
            typical_empty_mass: Some(kg(570.)),
            configurations: &[
                PresetConfiguration {
                    id: "25-3m",
                    name: Some("25.3 m"),
                    // EASA.A.512, page 11
                    wing_area: Some(m2(15.4)),
                    ..edition(Polar::from_coefficients((0.79, -0.97, 0.64), kg(616.)))
                },
                PresetConfiguration {
                    id: "28-3m",
                    name: Some("28.3 m"),
                    // EASA.A.512, page 11
                    wing_area: Some(m2(16.5)),
                    stall_speed: STALL_SPEED,
                    ..edition(Polar::from_coefficients((0.63, -0.58, 0.42), kg(660.)))
                },
            ],
            ..PRESET
        },
    ],
};
