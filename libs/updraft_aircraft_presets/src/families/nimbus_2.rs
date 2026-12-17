use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, Vne, WaterTank,
};

// Sources:
//
// - "LBA 286 2", "LBA 286 2B", and "LBA 286 2C": Type certificate data sheet LBA 286,
//   parts Nimbus-2, Nimbus-2B, and Nimbus-2C, issue 15, September 1990. The page
//   numbers include the title page.
// - "LBA 798": Type certificate data sheet LBA 798, Nimbus-2M, issue 2, February 1982.
//   The page numbers are the ones at the top of each page.
// - "FAA G26EU": FAA type certificate data sheet G26EU, Nimbus-2 and Nimbus-2B,
//   revision 3, February 2022
// - "Company page": Page about the Nimbus-2 in the company history on the website of
//   Schempp-Hirth, archived in July 2001
// - "Johnson report": R. H. Johnson, A Flight Test Evaluation of the Jantar 1 and 2A,
//   Soaring, April 1977. It also contains the measured polar of a Nimbus-2.
// - "BGA 2", "BGA 2B", and "BGA 2C": BGA glider data sheets Nimbus 2 (November 2012),
//   Nimbus 2b (April 2008), and Nimbus 2c (March 2003). The British Gliding
//   Association (BGA) made them from the manuals and its own data. They are only in use
//   for values that no other source gives.
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// No manual was available for any variant. The sources do not give the stall speed,
// the approach speed, the switch speeds of the flaps, the dump time, and the arm of the
// water. The capacity of the tanks is only known for the 2 and the 2B.
//
// Serial number 184 of the 2B has longer tips and a span of 20.46 m (LBA 286 2B, page 4).
// It has no configuration, because no source gives its polar.

/// The wing area of all variants. Company page, for the 2C.
///
/// The 2 and the 2B have the same span as the 2C (LBA 286 2, page 3, LBA 286 2B, page 2,
/// and LBA 286 2C, page 2). No source gives the span or the wing area of the 2M. The
/// value assumes that it has the wing of the Nimbus-2, because Schempp-Hirth developed
/// it from this variant (company page), and the certificates describe the same type of
/// wing (LBA 286 2, page 3, and LBA 798, page 2).
const WING_AREA: f64 = 14.4;

/// The measured polar of an unmodified Nimbus-2 without water. Johnson report, page 2,
/// figure 4, for a wing loading of 6.03 lb/ft², which is 29.44 kg/m².
///
/// No source gives a polar for the other variants. They use this one, because they have
/// the same wing geometry, see [`WING_AREA`]. The company page gives a best glide ratio of 47.5 at
/// 95 km/h for the 2C, and this polar has 47 at the same speed.
const POLAR: Polar = Polar::from_points(
    [
        (kmh(85.), mps(0.52)),
        (kmh(130.), mps(0.99)),
        (kmh(170.), mps(2.02)),
    ],
    kg(29.44 * WING_AREA),
);

const fn flap(name: &'static str, max_speed: Option<f64>) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: match max_speed {
            Some(speed) => Some(kmh(speed)),
            None => None,
        },
    }
}

const fn flaps(settings: &'static [FlapSetting]) -> Option<Flaps> {
    Some(Flaps::Settings {
        reference_mass: None,
        settings,
    })
}

const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

/// The values that all variants share.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    wing_area: Some(m2(WING_AREA)),
    // DMSt, page 1
    dmst_index: Some(114.),
    // OLC
    olc_handicap: Some(114.),
    ..PresetConfiguration::with_polar(POLAR)
};

/// The values that the 2 and the 2B share.
const NIMBUS_2_2B: PresetConfiguration = PresetConfiguration {
    // LBA 286 2, page 4, LBA 286 2B, page 3, and FAA G26EU, pages 2 and 3.
    //
    // The limits of the 2 are the ones for serial numbers 86, 104 to 109, and from 111.
    // The other aircraft have 530 kg and a V<sub>NE</sub> of 250 km/h without the optional
    // technical note 286-8 (LBA 286 2, pages 3 to 5).
    max_takeoff_mass: Some(kg(580.)),
    // FAA G26EU, pages 1 and 2. The table has steps: 209 km/h is the limit from 9,801 to
    // 19,700 ft, and 165 km/h is the limit from 19,701 to 32,800 ft.
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: Some(feet(9800.)),
        table: &[(feet(19700.), kmh(209.)), (feet(32800.), kmh(165.))],
    }),
    // BGA 2 and BGA 2B
    vra: Some(kmh(160.)),
    // LBA 286 2 and LBA 286 2B, page 3
    va: Some(kmh(160.)),
    max_winch_launch_speed: Some(kmh(120.)),
    max_aerotow_speed: Some(kmh(160.)),
    // FAA G26EU, pages 1 and 2
    max_landing_gear_speed: Some(kmh(270.)),
    max_airbrake_speed: Some(kmh(270.)),
    // LBA 286 2 and LBA 286 2B, page 3. The other serial numbers of the 2 (LBA 286 2,
    // page 5) have the settings +4 and +6 instead of +6 and +10.
    flaps: flaps(
        const {
            &[
                flap("-7", Some(270.)),
                flap("-4", Some(270.)),
                flap("0", Some(270.)),
                flap("+6", Some(160.)),
                flap("+10", Some(160.)),
                flap("L", Some(160.)),
            ]
        },
    ),
    // Company page, which gives "up to 210 L" for the wing made of glass fiber. The 2C
    // has a wing with carbon fiber (LBA 286 2C, page 2), so it does not use this value.
    water_tanks: Some(
        const {
            &[WaterTank {
                name: "Wing",
                capacity: liters(210.),
                dump_time: None,
                arm: None,
            }]
        },
    ),
    ..BASE
};

/// FAA G26EU, pages 2 and 3, which gives 22.44 in for the 2 and the 2B. BGA 2C gives
/// 570 mm for the 2C.
const SEATS: Option<Seats> = Some(Seats::One {
    arm: Some(mm(-570.)),
});

pub(crate) const FAMILY: Family = Family {
    name: "Nimbus 2",
    presets: &[
        Preset {
            id: "nimbus-2",
            name: "Nimbus 2",
            seats: SEATS,
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(355.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(430),
                // LBA 286 2, page 4
                center_of_gravity_limits: center_of_gravity_limits(290., 410.),
                ..NIMBUS_2_2B
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "nimbus-2b",
            name: "Nimbus 2B",
            seats: SEATS,
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(355.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(432),
                // LBA 286 2B, page 3
                center_of_gravity_limits: center_of_gravity_limits(290., 420.),
                ..NIMBUS_2_2B
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "nimbus-2c",
            name: "Nimbus 2C",
            seats: SEATS,
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(350.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(433),
                // LBA 286 2C, page 3
                max_takeoff_mass: Some(kg(650.)),
                // LBA 286 2C, page 3. No available source says how the speed decreases
                // with altitude.
                vne: Some(Vne {
                    speed: kmh(270.),
                    constant_up_to: None,
                    table: &[],
                }),
                // BGA 2C
                vra: Some(kmh(180.)),
                max_landing_gear_speed: Some(kmh(270.)),
                max_airbrake_speed: Some(kmh(270.)),
                // LBA 286 2C, page 3
                va: Some(kmh(180.)),
                max_winch_launch_speed: Some(kmh(150.)),
                max_aerotow_speed: Some(kmh(180.)),
                flaps: flaps(
                    const {
                        &[
                            flap("-7", Some(270.)),
                            flap("-4", Some(270.)),
                            flap("0", Some(270.)),
                            flap("+6", Some(180.)),
                            flap("+10", Some(180.)),
                            flap("L", Some(180.)),
                        ]
                    },
                ),
                center_of_gravity_limits: center_of_gravity_limits(290., 420.),
                ..BASE
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "nimbus-2m",
            name: "Nimbus 2M",
            seats: Some(Seats::One { arm: None }),
            // LBA 798, pages 1 and 2
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // LBA 798, page 3: 57 L, of which 2 L are unusable
                capacity: Some(liters(55.)),
                consumption_per_hour: None,
                arm: None,
            }),
            configurations: &[PresetConfiguration {
                weglide_id: Some(431),
                // LBA 798, page 2
                max_takeoff_mass: Some(kg(600.)),
                // LBA 798, page 2. No available source says how the speed decreases with
                // altitude.
                vne: Some(Vne {
                    speed: kmh(275.),
                    constant_up_to: None,
                    table: &[],
                }),
                va: Some(kmh(170.)),
                max_winch_launch_speed: Some(kmh(120.)),
                max_aerotow_speed: Some(kmh(170.)),
                // LBA 798, page 3, which does not give the maximum speeds
                flaps: flaps(
                    const {
                        &[
                            flap("-7", None),
                            flap("-4", None),
                            flap("0", None),
                            flap("+4", None),
                            flap("+6", None),
                            flap("L", None),
                        ]
                    },
                ),
                center_of_gravity_limits: center_of_gravity_limits(335., 445.),
                ..BASE
            }],
            ..Preset::EMPTY
        },
    ],
};
