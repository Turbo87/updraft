use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "PIK-20 manual": Lentokäsikirja PIK-20, May 1974 (Finnish)
// - "PIK-20 B manual": Lentokäsikirja PIK-20 B, September 1976, with change 1 of December
//   1976 (Finnish)
// - "PIK-20 D manual": Lentokäsikirja PIK-20 D, edition 2, February 1978 (Finnish)
// - "German PIK-20 D manual": Flughandbuch PIK-20 D, February 1977
// - "PIK-20 E manual": Flight Manual PIK-20 E, edition 2, January 1980
// - "PIK-20 E II manual": Flight Manual PIK-20 E II, August 1980
// - "Service manual": Service Manual PIK-20 E II
// - "EASA.SAS.A.023": EASA specification for the PIK-20 and the PIK-20B, issue 05, August
//   2021
// - "EASA.SAS.A.024": EASA specification for the PIK-20D, issue 05, August 2021
// - "EASA.SAS.A.085": EASA specification for the PIK-20 E and the PIK-20E II, issue 04,
//   April 2022
// - "LBA 814": LBA data sheet 814 for the PIK-20 E, issue 3, December 1993
// - "DGAC 170": DGAC data sheet 170 for the PIK 20 E II F and the PIK 30, edition 3,
//   October 1985
// - "English PIK-20 manual": Flight Manual PIK-20, edition 1, Finnish Transport Safety
//   Agency, for aircraft with the airworthiness directives M 9 and M 10
// - "English PIK-20 D manual": Flight Manual PIK-20 D, edition 1, September 1976
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-14, which has no page numbers
//
// The copies of the PIK-20 B manual and the German PIK-20 D manual have no title page. Their
// dates come from the list of documents on the website of Traficom, the Finnish authority.
//
// All arms of one preset have the same datum. For the PIK-20, the PIK-20B, and the
// PIK-20D, it is 1900 mm in front of the leading edge of the wing at the root rib. For the
// PIK-20E, it is 2113 mm in front of the first wing fitting tube.
//
// The flaps of the PIK-20 and the PIK-20B are also the airbrakes. They move down to 90°.
// The service bulletins M 9 and M 10 change a PIK-20 to the aileron system, the water
// tanks, and the maximum takeoff mass of the PIK-20B. The preset of the PIK-20B is valid
// for an aircraft with both changes.
//
// The PIK-20E also covers the PIK-20E II, which has another version of the engine, and the
// French PIK-20E II F. The speeds and the maximum masses are the same (DGAC 170, sections
// 1.2 and 1.4), and DGAC 170, section 0, calls the PIK-20E II F technically identical to the
// PIK-20E II. Only its nose ballast is different: 7 kg instead of 10 kg.
//
// The manuals do not decrease V_NE with altitude. They give no dump time.

/// EASA.SAS.A.023, pages 4 and 14, EASA.SAS.A.024, page 3, and page I-9 of the PIK-20 B
/// manual.
const CENTER_OF_GRAVITY_LIMITS: Option<CenterOfGravityLimits> =
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(2085.),
        aft: mm(2225.),
    }));

const fn wing_tank(capacity: f64, arm: f64) -> WaterTank {
    WaterTank {
        name: "Wing",
        capacity: liters(capacity),
        dump_time: None,
        arm: Some(mm(arm)),
    }
}

const fn vne(speed: f64) -> Option<Vne> {
    Some(Vne {
        speed: kmh(speed),
        constant_up_to: None,
        table: &[],
    })
}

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

/// The values that the PIK-20 and the PIK-20B share.
const fn with_flaps_as_airbrakes(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        weglide_id: Some(58),
        // PIK-20 manual and PIK-20 B manual, page I-1
        wing_area: Some(m2(10.)),
        // PIK-20 manual and PIK-20 B manual, page I-15
        min_approach_speed: Some(kmh(90.)),
        // PIK-20 manual and PIK-20 B manual, pages I-6 and I-7, and EASA.SAS.A.023, pages 2,
        // 3, and 12. Page I-6 of the PIK-20 manual gives 185 km/h for the winch launch, but the
        // specification limits both variants to 125 km/h.
        vne: vne(262.),
        vra: Some(kmh(242.)),
        va: Some(kmh(185.)),
        max_winch_launch_speed: Some(kmh(125.)),
        max_aerotow_speed: Some(kmh(185.)),
        // This is the limit for flap angles of more than 45°. The limit for smaller angles is
        // VNE.
        max_airbrake_speed: Some(kmh(200.)),
        center_of_gravity_limits: CENTER_OF_GRAVITY_LIMITS,
        ..PresetConfiguration::with_polar(polar)
    }
}

const PIK_20: PresetConfiguration = PresetConfiguration {
    // The DMSt list and the OLC list have only the PIK-20B.
    dmst_index: None,
    olc_handicap: None,
    // PIK-20 manual, page I-20, and EASA.SAS.A.023, page 2. It is 450 kg with M 10.
    max_takeoff_mass: Some(kg(400.)),
    // PIK-20 manual, page I-6 (capacity) and page I-22 (arm)
    water_tanks: Some(&[wing_tank(2. * 40., 2130.)]),
    // PIK-20 manual, page I-24, for +10°. The landing setting from 60° to 90° extends the
    // airbrakes. The table on page I-16 gives lower speeds, for example 62 km/h for +15°.
    stall_speed: Some(StallSpeed {
        speed: kmh(67.),
        mass: Some(kg(320.)),
    }),
    // PIK-20 B manual, page I-18, diagram a (switch speeds), which is for aircraft with the
    // aileron system of the PIK-20. The PIK-20 manual, page I-17, gives only one optimum
    // speed for each angle. Maximum speeds: PIK-20 manual, page I-7.
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(320.)),
        settings: &[
            flap("-8", Some(160.), 262.),
            flap("-4", Some(130.), 262.),
            flap("0", Some(86.), 262.),
            flap("+4", Some(75.), 262.),
            flap("+8", Some(71.), 262.),
            flap("+90", None, 200.),
        ],
    }),
    // PIK-20 manual, page I-24: minimum sink rate, best glide ratio of 39.5, and the speed
    // for 2 m/s. The diagram is only for 380 kg.
    ..with_flaps_as_airbrakes(Polar::from_points(
        [
            (kmh(73.), mps(0.58)),
            (kmh(90.), mps(90. / 3.6 / 39.5)),
            (kmh(162.), mps(2.)),
        ],
        kg(320.),
    ))
};

/// The values are for an aircraft with coupled flaps and ailerons. The PIK-20 B manual calls
/// the coupling an accessory that the pilot can disconnect (page I-3). Without it, the stall
/// speed, the switch speeds, and the polar are similar to the PIK-20 (pages I-18 and I-26).
const PIK_20B: PresetConfiguration = PresetConfiguration {
    // DMSt, page 3
    dmst_index: Some(102.),
    // OLC
    olc_handicap: Some(102.),
    // PIK-20 B manual, page I-9, and EASA.SAS.A.023, page 12
    max_takeoff_mass: Some(kg(450.)),
    // PIK-20 B manual, page I-6 (capacity) and page I-24 (arm)
    water_tanks: Some(&[wing_tank(2. * 70., 2130.)]),
    // PIK-20 B manual, page I-26, for +10°. The landing setting of 60° or more extends the
    // airbrakes.
    stall_speed: Some(StallSpeed {
        speed: kmh(63.),
        mass: Some(kg(320.)),
    }),
    // PIK-20 B manual, page I-18, diagram b (switch speeds), and page I-7 (maximum speeds).
    // The diagram also has a setting -12°, but the flaps move up only to -8° (page I-12, and
    // EASA.SAS.A.023, page 12).
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(320.)),
        settings: &[
            flap("-8", Some(151.), 262.),
            flap("-4", Some(100.), 262.),
            flap("0", Some(85.), 262.),
            flap("+4", Some(76.), 262.),
            flap("+8", Some(67.), 262.),
            flap("+90", None, 200.),
        ],
    }),
    // PIK-20 B manual, page I-26: minimum sink rate, best glide ratio of 39.5, and the speed
    // for 2 m/s. The printed curve is up to 5 % better near the best glide speed.
    ..with_flaps_as_airbrakes(Polar::from_points(
        [
            (kmh(73.), mps(0.58)),
            (kmh(97.), mps(97. / 3.6 / 39.5)),
            (kmh(167.), mps(2.)),
        ],
        kg(320.),
    ))
};

/// A page number without the name of a document is valid for the PIK-20 D manual.
const PIK_20D: PresetConfiguration = PresetConfiguration {
    id: "default",
    weglide_id: Some(56),
    // DMSt, page 3
    dmst_index: Some(104.),
    // OLC
    olc_handicap: Some(104.),
    // Page I-1
    wing_area: Some(m2(10.)),
    // Page I-7, and EASA.SAS.A.024, page 2
    max_takeoff_mass: Some(kg(450.)),
    // Page I-5 (capacity) and page I-18 (arm)
    water_tanks: Some(&[wing_tank(2. * 70., 2130.)]),
    // Page I-20, for the flap setting +16°. Page I-13 gives 60 km/h.
    stall_speed: Some(StallSpeed {
        speed: kmh(61.),
        mass: Some(kg(300.)),
    }),
    // Page I-13
    min_approach_speed: Some(kmh(90.)),
    // Page I-6, and EASA.SAS.A.024, page 3. VRA is the limit without water. It increases
    // linearly to 240 km/h with full water tanks.
    vne: vne(292.),
    vra: Some(kmh(200.)),
    va: Some(kmh(190.)),
    max_winch_launch_speed: Some(kmh(125.)),
    max_aerotow_speed: Some(kmh(190.)),
    // The sources give no maximum speed for the airbrakes.
    max_airbrake_speed: None,
    // Page I-21 (switch speeds) and page I-6 (maximum speeds), and EASA.SAS.A.024, page 3.
    // The German PIK-20 D manual, page I-5, permits 210 km/h from +4° to +12°.
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(320.)),
        settings: &[
            flap("-12", Some(170.), 292.),
            flap("-8", Some(150.), 292.),
            flap("-4", Some(100.), 292.),
            flap("0", Some(83.), 292.),
            flap("+4", Some(73.), 150.),
            flap("+8", Some(65.), 150.),
            flap("+12", None, 150.),
            flap("+16", None, 150.),
        ],
    }),
    center_of_gravity_limits: CENTER_OF_GRAVITY_LIMITS,
    // Page I-17 recommends a position about 20 mm in front of the aft limit, for pleasant
    // handling. The English and the German PIK-20 D manuals do not have this advice.
    center_of_gravity_caution_share: Some(20. / (2225. - 2085.)),
    // Page I-20: minimum sink rate, best glide ratio of 40.5, and the speed for 2 m/s
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(73.), mps(0.56)),
            (kmh(95.), mps(95. / 3.6 / 40.5)),
            (kmh(166.), mps(2.)),
        ],
        kg(300.),
    ))
};

/// A page number without the name of a document is valid for the PIK-20 E manual and for the
/// PIK-20 E II manual.
const PIK_20E: PresetConfiguration = PresetConfiguration {
    id: "default",
    weglide_id: Some(57),
    // DMSt, page 3
    dmst_index: Some(104.),
    // OLC
    olc_handicap: Some(104.),
    // Page I-1
    wing_area: Some(m2(10.)),
    // Page I-10
    max_takeoff_mass: Some(kg(470.)),
    // Page I-6 (capacity) and page I-40 (arm). Aircraft with the serial numbers 20203 to
    // 20246 have two tanks with 60 L each (EASA.SAS.A.085, page 2).
    water_tanks: Some(&[wing_tank(2. * 40., 2270.)]),
    // Page I-42, for the flap setting +16°
    stall_speed: Some(StallSpeed {
        speed: kmh(67.),
        mass: Some(kg(360.)),
    }),
    // Page I-15, without water. Page I-33 gives 95 km/h at 370 kg.
    min_approach_speed: Some(kmh(100.)),
    // Page I-8. Aircraft with the serial numbers 20203 to 20214 and 20216 to 20220 do not
    // permit the winch launch (EASA.SAS.A.085, page 6).
    vne: vne(280.),
    vra: Some(kmh(215.)),
    va: Some(kmh(190.)),
    max_winch_launch_speed: Some(kmh(125.)),
    max_aerotow_speed: Some(kmh(190.)),
    // LBA 814, page 3
    max_airbrake_speed: Some(kmh(280.)),
    // Page I-49 (switch speeds) and page I-9 (maximum speeds). The diagram starts at 70 km/h,
    // so it does not show the lower end of the range for +12°.
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(360.)),
        settings: &[
            flap("-12", Some(185.), 280.),
            flap("-8", Some(165.), 280.),
            flap("-4", Some(110.), 280.),
            flap("0", Some(90.), 280.),
            flap("+4", Some(80.), 215.),
            flap("+8", Some(74.), 215.),
            flap("+12", None, 215.),
            flap("+16", None, 155.),
        ],
    }),
    // Page I-10
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(2267.),
        aft: mm(2443.),
    })),
    // Page I-37, note 3, recommends a tolerance of about 20 mm from the aft limit, for more
    // stability.
    center_of_gravity_caution_share: Some(20. / (2443. - 2267.)),
    // Page I-42 (minimum sink rate, and best glide ratio of 39.5) and page I-43 (170 km/h).
    // The printed curve has a best glide ratio of 41. The quadratic curve is within 0.03 m/s
    // of it from 80 to 180 km/h.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(77.), mps(0.61)),
            (kmh(103.), mps(103. / 3.6 / 39.5)),
            (kmh(170.), mps(1.88)),
        ],
        kg(360.),
    ))
};

/// The loading of the variants without an engine.
///
/// The manuals use the arm of 1460 mm for a pilot of 85 kg: PIK-20 manual, page I-22,
/// PIK-20 B manual, page I-24, and PIK-20 D manual, page I-18. The PIK-20 D manual, page
/// I-17, requires this arm for all calculations, although the arm is from 1400 to 1500 mm.
const GLIDER: Preset = Preset {
    seats: Some(Seats::One {
        arm: Some(mm(1460.)),
    }),
    // PIK-20 manual, pages I-20 and I-22, PIK-20 B manual, pages I-22 and I-24, and PIK-20 D
    // manual, pages I-7 and I-18. The manuals do not give the mass of one plate.
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(10.),
        piece_mass: None,
        arm: Some(mm(230.)),
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "PIK-20",
    presets: &[
        Preset {
            id: "pik-20",
            name: "PIK-20",
            alternative_names: &["PIK-20A"],
            // English PIK-20 manual, page I-2
            typical_empty_mass: Some(kg(240.)),
            configurations: &[PIK_20],
            ..GLIDER
        },
        Preset {
            id: "pik-20b",
            name: "PIK-20B",
            // PIK-20 B manual, page I-2, with a wing spar of glass fiber. It is 220 kg
            // with a spar of carbon fiber.
            typical_empty_mass: Some(kg(240.)),
            configurations: &[PIK_20B],
            ..GLIDER
        },
        Preset {
            id: "pik-20d",
            name: "PIK-20D",
            // English PIK-20 D manual, page I-2
            typical_empty_mass: Some(kg(225.)),
            configurations: &[PIK_20D],
            ..GLIDER
        },
        Preset {
            id: "pik-20e",
            name: "PIK-20E",
            alternative_names: &["PIK-20E II", "PIK-20E II F"],
            // Page I-40, for a pilot of 78 kg. The arm is 1420 mm for a short pilot and
            // 1500 mm for a tall pilot (page I-39).
            seats: Some(Seats::One {
                arm: Some(mm(1480.)),
            }),
            // Service manual, page II-36
            baggage_arm: Some(mm(2200.)),
            // Page I-10 (mass), and EASA.SAS.A.085, page 4 (arm). Another holder at the tail
            // wheel takes 3 kg at 6100 mm. The battery compartment of aircraft with the
            // serial numbers 20203 to 20227 takes 11 kg at 3730 mm, with the battery. The
            // manuals do not give the mass of one plate.
            trim_ballast: Some(TrimBallast {
                name: "Nose",
                max_mass: kg(10.),
                piece_mass: None,
                arm: Some(mm(255.)),
            }),
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // Page I-6: 29 L with 1 L of unusable fuel. Aircraft with the serial numbers
                // 20203 to 20214 and 20216 to 20220 have 32 L of usable fuel
                // (EASA.SAS.A.085, page 4).
                capacity: Some(liters(28.)),
                // Page I-44, for the climb. It is 17.2 L/h in cruise flight.
                consumption_per_hour: Some(liters(22.4)),
                // Page I-40
                arm: Some(mm(1900.)),
            }),
            typical_empty_mass: Some(kg(310.)),
            configurations: &[PIK_20E],
            ..Preset::EMPTY
        },
    ],
};
