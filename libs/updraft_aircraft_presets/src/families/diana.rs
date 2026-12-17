use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Polar,
    Preset, PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};
use updraft_units::Speed;

// Sources:
//
// - "Manual": Flight Manual SZD-56-2 "Diana-2", issue I, March 2006, English
//   edition. Issue II of July 2015 was not available.
// - "EASA.A.451": Type certificate data sheet EASA.A.451, issue 04, April 2026
// - "EASA AD": Airworthiness directive EASA AD 2026-0068, March 2026, for all
//   aircraft of the type SZD-56-2
// - "Polish AD": Airworthiness directive SP-0004-2026-A of the Polish Civil Aviation
//   Authority, August 2026, for two aircraft of the type SZD-56-3
// - "Service letter": Service Information Letter AV-SIL-002-2026, Avionic, issue 1,
//   April 2026, for the SZD-56-2 and the SZD-56-3
// - "FES report": Diana-2 FES First Impressions, June 2020, published on the website
//   of the manufacturer of the FES. An owner wrote it about one SZD-56-3.
// - "Johnson": R. H. Johnson, A Flight Test Evaluation of the SZD-56-1 Diana
//   Sailplane, Soaring, April 1999. Page 30 was not available.
// - "Johnson 2006": R. H. Johnson, A Flight Test Evaluation of the SZD 56-2 Diana 2
//   Racing Class Sailplane, on the website dianasailplanes.com of the American dealer
// - "Dealer website": SZD-56-1 page on the archived website dianasailplanes.com,
//   April 2002
// - "Designer website": SZD-56-1 pages on the archived website beres.com.pl,
//   November 2004. The designer held the type certificate at this time.
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// The datum of all arms is the leading edge of the wing at the root rib.
//
// No available source gives the arms of the pilot, the baggage, or the water tanks.
// The Manual refers to the Technical Service Manual, which was not available.
//
// EASA.A.451, pages 5 and 10, prohibits winch launches for the SZD-56-1 and the
// SZD-56-2.
//
// The Diana 3 and the Diana 4 ER are not in this family, because they have other wings
// with a span of 18 m. The Diana 3 has its own family.

/// The SZD-56-1. Its flight manual was not available.
const SZD_56_1: PresetConfiguration = PresetConfiguration {
    id: "default",
    weglide_id: Some(31),
    // EASA.A.451, page 4
    wing_area: Some(m2(8.16)),
    // DMSt, page 3
    dmst_index: Some(112.),
    // OLC
    olc_handicap: Some(112.),
    // EASA.A.451, page 5
    max_takeoff_mass: Some(kg(410.)),
    // Designer website, page "Wings". It gives approximately one minute for the
    // complete water. The tail tank empties together with the wing tanks.
    water_tanks: Some(&[
        WaterTank {
            name: "Wing",
            capacity: liters(2. * (45. + 35.)),
            dump_time: Some(seconds(60)),
            arm: None,
        },
        WaterTank {
            name: "Tail",
            capacity: liters(5.8),
            dump_time: Some(seconds(60)),
            arm: None,
        },
    ]),
    // Johnson, page 32, measured with flaps at +14°
    stall_speed: Some(StallSpeed {
        speed: kt(38.),
        mass: Some(lb(573.)),
    }),
    // EASA.A.451, page 4, which gives no altitude for the VNE. The airbrakes have no
    // lower limit than the VNE.
    vra: Some(kmh(195.)),
    va: Some(kmh(195.)),
    max_aerotow_speed: Some(kmh(140.)),
    max_airbrake_speed: Some(kmh(270.)),
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: None,
        table: &[],
    }),
    // Johnson, pages 31 and 32 (settings and switch speeds), and EASA.A.451, page 4
    // (maximum speeds). The switch speeds are the results of Johnson's drag
    // measurements. He measured no difference between -4° and 0° from 96 to 108 kt.
    flaps: Some(Flaps::Settings {
        reference_mass: Some(lb(573.)),
        settings: &[
            flap("-4", Some(kt(105.)), 270.),
            flap("0", Some(kt(75.)), 270.),
            flap("+4", Some(kt(48.)), 175.),
            flap("+8", None, 175.),
            flap("+14", None, 175.),
        ],
    }),
    // EASA.A.451, page 5
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(105.),
        aft: mm(257.),
    })),
    // Johnson, figure 3 on page 31. The measured points scatter, so these points are on
    // the quadratic curve with the smallest error. Its best glide ratio is 42. Johnson
    // gives 45, which is the value of the best measured points. The sink rates in the
    // diagram of the manufacturer (Dealer website) are 10 to 20 % lower.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.59)),
            (kmh(130.), mps(1.08)),
            (kmh(170.), mps(1.98)),
        ],
        lb(573.),
    ))
};

/// The values that the SZD-56-2 and the SZD-56-3 share. They have the same wing
/// (Service letter, page 2) and the same limits for the center of gravity.
const fn szd_56_2_wing(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        // Manual, page 1.4
        wing_area: Some(m2(8.64)),
        // DMSt, page 3
        dmst_index: Some(116.),
        // OLC
        olc_handicap: Some(115.),
        // Manual, page 4.10 (capacity), and page 4.12 (dump time). The Manual says only
        // that the tail tank empties in less time than the wing tanks, so this is an
        // upper limit. The FES report, page 8, gives the same capacity for the SZD-56-3.
        // A light pilot cannot fill the tail tank completely (Manual, page 6.4).
        //
        // The wing tanks are not in the list, because the EASA AD, page 4, and the
        // Service letter, page 3, prohibit water in the wing. They have a capacity of
        // 2 x 81.4 L (front) and 2 x 42.5 L (rear), and empty in 3 minutes.
        water_tanks: Some(
            const {
                &[WaterTank {
                    name: "Tail",
                    capacity: liters(5.6),
                    dump_time: Some(seconds(3 * 60)),
                    arm: None,
                }]
            },
        ),
        // Manual, page 5.3, flaps at +28°
        stall_speed: Some(StallSpeed {
            speed: kmh(70.),
            mass: Some(kg(283.)),
        }),
        // Manual, page 2.6. The FES report, page 4, gives the same limits.
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(201.7),
            aft: mm(361.8),
        })),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The SZD-56-2.
///
/// The EASA AD is an interim action, because the wing failed a static test. It has
/// priority over the limits of the Manual and of EASA.A.451, page 9, which permit
/// 500 kg, a V<sub>RA</sub> and V<sub>A</sub> of 198 km/h, and higher values for
/// V<sub>NE</sub> (275 or 277 km/h) and for the flap settings above +8 (212 or
/// 224 km/h).
const SZD_56_2: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(1),
    // EASA AD, page 4
    max_takeoff_mass: Some(kg(297.)),
    vra: Some(kmh(157.)),
    va: Some(kmh(157.)),
    // Manual, page 2.4, for 297 kg
    min_approach_speed: Some(kmh(94.)),
    // Manual, page 2.3
    max_aerotow_speed: Some(kmh(139.)),
    max_landing_gear_speed: Some(kmh(200.)),
    // EASA.A.451, page 9, permits extended airbrakes up to the VNE
    max_airbrake_speed: Some(kmh(265.)),
    vne: Some(Vne {
        // EASA AD, page 4, which gives no altitude
        speed: kmh(265.),
        // Manual, page 2.4, for a VNE of 277 km/h at low altitude. The calculation is
        // 1 km/h too high at 4000 and 5000 m.
        constant_up_to: Some(meters(2000.)),
        table: &[
            (meters(3000.), kmh(264.)),
            (meters(4000.), kmh(249.)),
            (meters(5000.), kmh(236.)),
            (meters(6000.), kmh(224.)),
            (meters(8000.), kmh(200.)),
            (meters(10000.), kmh(177.)),
        ],
    }),
    // Manual, page 5.6 (switch speeds), and EASA AD, page 4 (maximum speeds). The
    // Manual, page 4.9, recommends +28 only for the landing.
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(242.)),
        settings: &szd_56_2_flaps([160., 130., 91., 72., 66., 62.], 265., 149.),
    }),
    // Manual, page 5.4. The diagram is calculated. The sink rates that Johnson 2006
    // measured at 6.34 lb/ft² are 3 to 9 % higher for the same mass.
    ..szd_56_2_wing(Polar::from_points(
        [
            (kmh(90.), mps(0.51)),
            (kmh(130.), mps(0.97)),
            (kmh(170.), mps(1.90)),
        ],
        kg(242.),
    ))
};

/// The SZD-56-3 with an FES.
///
/// It has no type certificate and no available flight manual. The landing gear speed
/// is empty, because newer aircraft have an electric landing gear.
const SZD_56_3: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(484),
    // Service letter, page 3, column "Revised". The limit is 330 kg for the French
    // ultralight variant SZD-56-3-1 (identification sheet B103SF04170E, February 2024).
    max_takeoff_mass: Some(kg(380.)),
    vra: Some(kmh(150.)),
    va: Some(kmh(150.)),
    vne: Some(Vne {
        speed: kmh(219.),
        constant_up_to: None,
        table: &[],
    }),
    // Manual, page 5.6 (switch speeds), and Polish AD, appendix 1 (maximum speeds). The
    // Service letter gives no limit for the flaps of the other aircraft.
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(312.)),
        settings: &szd_56_2_flaps([179., 148., 103., 82., 75., 71.], 219., 139.),
    }),
    // Manual, page 5.4. This is the polar of the SZD-56-2 for the next higher mass,
    // because the SZD-56-3 is too heavy for the curve for 242 kg. The FES report, page
    // 10, shows higher measured sink rates, but from only one day with unsteady air.
    ..szd_56_2_wing(Polar::from_points(
        [
            (kmh(90.), mps(0.52)),
            (kmh(130.), mps(0.82)),
            (kmh(170.), mps(1.51)),
        ],
        kg(312.),
    ))
};

const fn flap(name: &'static str, switch_speed: Option<Speed>, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed,
        max_speed: Some(kmh(max_speed)),
    }
}

/// The flap settings of the SZD-56-2 and the SZD-56-3. The two maximum speeds are for
/// the settings up to +8 and for the settings above +8.
const fn szd_56_2_flaps(
    switch_speeds: [f64; 6],
    max_speed: f64,
    max_speed_above_8: f64,
) -> [FlapSetting; 7] {
    let [first, second, third, fourth, fifth, sixth] = switch_speeds;
    [
        flap("-2", Some(kmh(first)), max_speed),
        flap("0", Some(kmh(second)), max_speed),
        flap("+3", Some(kmh(third)), max_speed),
        flap("+8", Some(kmh(fourth)), max_speed),
        flap("+14", Some(kmh(fifth)), max_speed_above_8),
        flap("+21", Some(kmh(sixth)), max_speed_above_8),
        flap("+28", None, max_speed_above_8),
    ]
}

pub(crate) const FAMILY: Family = Family {
    name: "Diana",
    presets: &[
        Preset {
            id: "diana",
            name: "Diana",
            alternative_names: &[
                "SZD-56-1 Diana",
                "SZD-56 Diana",
                "SZD-56-1",
                "SZD-56",
                "Diana 1",
            ],
            // EASA.A.451, page 5
            typical_empty_mass: Some(kg(182.)),
            seats: Some(Seats::One { arm: None }),
            // EASA.A.451, page 3
            engine: Some(Engine::None),
            configurations: &[SZD_56_1],
            ..Preset::EMPTY
        },
        Preset {
            id: "diana-2",
            name: "Diana 2",
            alternative_names: &["SZD-56-2 Diana 2", "SZD-56-2"],
            seats: Some(Seats::One { arm: None }),
            // EASA.A.451, page 7
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(182.)),
            configurations: &[SZD_56_2],
            ..Preset::EMPTY
        },
        Preset {
            id: "diana-2-fes",
            name: "Diana 2 FES",
            alternative_names: &[
                "SZD-56-3 Diana 2 FES",
                "SZD-56-2 Diana 2 FES",
                "SZD-56-3 FES Diana2 FE",
                "SZD-56-3",
            ],
            // FES report, page 4. This is the weighing record of the manufacturer for one
            // aircraft.
            typical_empty_mass: Some(kg(262.)),
            seats: Some(Seats::One { arm: None }),
            // FES report, page 7: the flight manual does not permit a self-launch.
            // The aircraft had batteries with 4 or 5 kWh, and no source gives their mass.
            engine: Some(Engine::Sustainer(Drive::Electric)),
            configurations: &[SZD_56_3],
            ..Preset::EMPTY
        },
    ],
};
