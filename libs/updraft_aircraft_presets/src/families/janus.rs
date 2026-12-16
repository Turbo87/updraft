use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};
use updraft_units::Length;

// Sources:
//
// - "Janus manual": Flight and Service Manual Janus, July 1975, without
//   amendments
// - "B manual": Flight and Service Manual Janus B, March 1978, with changed pages
//   up to July 1999. Page 20a (water ballast) was not available.
// - "German B manual": Flug- und Wartungshandbuch Janus B, March 1978, without
//   changed pages
// - "C manual": Flight Manual Janus C, June 1980, with changed pages up to
//   technical note 295-25, June 1994. The changed page 9 with the trim ballast was
//   not available.
// - "Ce manual": Manuel de vol Janus Ce, edition 1, July 1991, revision 0
// - "Ce maintenance manual": Maintenance Manual Janus Ce, June 1991, revision 3,
//   August 2007
// - "TN list": Summary of Schempp-Hirth technical notes for the data sheet 295,
//   without a date, as of 2026-12-13
// - "LBA 295 Janus", "LBA 295 C", and "LBA 295 Ce": Type certificate data sheet
//   LBA 295, part Janus, issue 9, July 1990, part Janus C, issue 11, July 1994,
//   and part Janus Ce, issue 1, November 1991
// - "LBA 809 CM" and "LBA 809 CT": Type certificate data sheet LBA 809, part Janus
//   CM, issue 9, March 1994, and part Janus CT, issue 3, April 1992. The page
//   numbers include the title page.
// - "BGA CT sheet": BGA glider data sheet Janus CT, November 2002
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// No manual of the CM and the CT was available. Their limits come from the
// certificate. The other values come from the manuals of the C and the Ce, for
// the parts that are the same. The Ce, the CM, and the CT have the same polar
// diagram (Ce manual, page 46). The C can have the fuselage of the CM or the CT
// (LBA 295 C, page 5), and the Ce can have the fuselage of the CT (LBA 295 Ce,
// page 4).
//
// The DMSt list, the OLC list, and WeGlide also contain the CM with a retractable
// landing gear and the CT with a fixed one. They have no preset. The certificate
// gives the CM a fixed main wheel, except serial number 10 (LBA 809 CM, pages 3 and
// 6). It gives the CT only a retractable landing gear (LBA 809 CT, page 3).

/// The area of the wing with 18.2 m.
///
/// The value comes from the previous built-in polar list. No available manual
/// prints it. The copy of the German B manual has the same value as a handwritten
/// note on page 21.
const WING_AREA_18M: f64 = 16.6;

/// The area of the wing with 20 m. C manual and Ce manual, page 4.
const WING_AREA_20M: f64 = 17.4;

/// The polar for 18.2 m with two seats occupied and a wing loading of 36.5 kg/m².
///
/// Janus manual and B manual, diagram in the appendix. Both manuals contain the
/// same diagram. Page 11 gives the flight performance for this wing loading. The
/// curve for 30.5 kg/m² is only for one occupied seat.
const POLAR_18M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.7)),
        (kmh(130.), mps(0.99)),
        (kmh(170.), mps(1.71)),
    ],
    kg(36.5 * WING_AREA_18M),
);

/// The polar for 20 m and a wing loading of 30 kg/m², with the best flap setting at
/// each speed.
///
/// Ce maintenance manual, diagram 7. Page 46 of the Ce manual shows the same
/// diagram. The C uses it too, because it has the same span and wing area. No
/// source gives a polar with a fixed landing gear, so the polar can be too good for
/// it.
const POLAR_20M_LOW: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.58)),
        (kmh(130.), mps(1.04)),
        (kmh(170.), mps(1.9)),
    ],
    kg(30. * WING_AREA_20M),
);

/// The polar for 20 m and a wing loading of 40 kg/m², from the same diagram. The
/// variants with an engine use it, because their empty mass is higher.
const POLAR_20M_HIGH: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.69)),
        (kmh(130.), mps(0.9)),
        (kmh(170.), mps(1.58)),
    ],
    kg(40. * WING_AREA_20M),
);

const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

const fn stall_speed(speed: f64, mass: f64) -> Option<StallSpeed> {
    Some(StallSpeed {
        speed: kmh(speed),
        mass: Some(kg(mass)),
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

const fn flaps(reference_mass: f64, settings: &'static [FlapSetting]) -> Option<Flaps> {
    Some(Flaps::Settings {
        reference_mass: Some(kg(reference_mass)),
        settings,
    })
}

/// The values that the Janus and the B share. The page numbers are valid for the
/// Janus manual and the B manual.
const BASE_18M: PresetConfiguration = PresetConfiguration {
    id: "default",
    weglide_id: Some(364),
    wing_area: Some(m2(WING_AREA_18M)),
    // DMSt, page 8
    dmst_index: Some(102.),
    // OLC
    olc_handicap: Some(102.),
    // Page 3
    max_takeoff_mass: Some(kg(620.)),
    va: Some(kmh(170.)),
    vne: Some(Vne {
        speed: kmh(220.),
        constant_up_to: None,
        table: &[],
    }),
    max_winch_launch_speed: Some(kmh(120.)),
    max_aerotow_speed: Some(kmh(170.)),
    max_airbrake_speed: Some(kmh(220.)),
    // Page 4, start of the yellow arc. Page 3 gives 220 km/h for rough air, which is
    // equal to the V<sub>NE</sub>. The certificate gives no speed for rough air.
    vra: Some(kmh(170.)),
    // Page 11. The B manual gives this speed for flap +8, and the Janus manual does
    // not name the setting. The marking of the airspeed indicator on page 4 gives
    // about the same speed with setting L: 75 km/h is 1.1 times the stall speed at
    // 620 kg.
    stall_speed: stall_speed(70., 36.5 * WING_AREA_18M),
    // Page 13. This is the lower end of the range from 90 to 100 km/h.
    min_approach_speed: Some(kmh(90.)),
    ..PresetConfiguration::with_polar(POLAR_18M)
};

/// The values that all variants with 20 m share.
const fn base_20m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        wing_area: Some(m2(WING_AREA_20M)),
        // C manual and Ce manual, page 8, LBA 809 CM and LBA 809 CT, page 4. The limit
        // of the CM with serial number 37 is 725 kg.
        max_takeoff_mass: Some(kg(700.)),
        // C manual and Ce manual, page 5, LBA 809 CM and LBA 809 CT, page 4
        vra: Some(kmh(180.)),
        va: Some(kmh(180.)),
        max_winch_launch_speed: Some(kmh(150.)),
        max_aerotow_speed: Some(kmh(180.)),
        // C manual, page 5, and Ce manual, page 5a. The certificate of the CM and the
        // CT gives the same V<sub>NE</sub>, but no limits for higher altitudes.
        vne: Some(Vne {
            speed: kmh(250.),
            constant_up_to: Some(meters(2000.)),
            table: const {
                &[
                    (meters(3000.), kmh(240.)),
                    (meters(4000.), kmh(227.)),
                    (meters(5000.), kmh(215.)),
                    (meters(6000.), kmh(205.)),
                    (meters(7000.), kmh(193.)),
                    (meters(8000.), kmh(182.)),
                    (meters(9000.), kmh(172.)),
                    (meters(10000.), kmh(161.)),
                    (meters(12000.), kmh(140.)),
                ]
            },
        }),
        // C manual and Ce manual, page 39. The manuals recommend the airbrakes at high
        // speeds only in an emergency. The CM with serial number 37 has larger
        // airbrakes (LBA 809 CM, page 7).
        max_airbrake_speed: Some(kmh(250.)),
        // C manual and Ce manual, page 17
        min_approach_speed: Some(kmh(105.)),
        // C manual and Ce manual, page 40 (capacity), and Ce maintenance manual, page
        // 6.6.2 (arm)
        water_tanks: Some(
            const {
                &[WaterTank {
                    name: "Wing",
                    capacity: liters(2. * 120.),
                    dump_time: None,
                    arm: Some(mm(188.)),
                }]
            },
        ),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The C with both types of landing gear. The page numbers are valid for the C
/// manual.
const JANUS_C: PresetConfiguration = PresetConfiguration {
    // Page 35, flap +8. The table on page 37 has no speed for setting L. The markings
    // of the airspeed indicator on page 17 show that the stall speed with setting L
    // is about the same as with +8: 81 km/h is 1.1 times the stall speed at 700 kg,
    // and page 37 gives 73 km/h for +8 at this mass.
    stall_speed: stall_speed(65., 31.5 * WING_AREA_20M),
    // Page 5 (maximum speeds) and page 36 (switch speeds)
    flaps: flaps(
        31.5 * WING_AREA_20M,
        &[
            flap("-7", Some(150.), 250.),
            flap("-4", Some(110.), 250.),
            flap("0", Some(90.), 250.),
            flap("+8", Some(75.), 250.),
            flap("L", None, 140.),
        ],
    ),
    // Page 11
    center_of_gravity_limits: center_of_gravity_limits(40., 270.),
    ..base_20m(POLAR_20M_LOW)
};

/// The flap settings of the Ce, the CM, and the CT. Ce manual, page 36 (switch
/// speeds). LBA 295 Ce, page 3, LBA 809 CM and LBA 809 CT, page 4 (maximum speeds).
const FLAPS_CE: Option<Flaps> = flaps(
    593.,
    &[
        flap("-7", Some(160.), 250.),
        flap("-4", Some(130.), 250.),
        flap("0", Some(90.), 250.),
        flap("+8", Some(75.), 250.),
        flap("L", None, 140.),
    ],
);

/// The variants with an engine.
const POWERED: PresetConfiguration = PresetConfiguration {
    // Ce manual, page 37, flap +8. The table gives setting L only with extended
    // airbrakes.
    stall_speed: stall_speed(73., 700.),
    flaps: FLAPS_CE,
    // LBA 809 CM, page 5, and LBA 809 CT, page 4. The forward limit of the CM with
    // serial number 37 is 125 mm.
    center_of_gravity_limits: center_of_gravity_limits(90., 270.),
    ..base_20m(POLAR_20M_HIGH)
};

/// DMSt, page 8, and OLC, for 20 m with a fixed landing gear
const fn fixed_gear(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        dmst_index: Some(106.),
        olc_handicap: Some(106.),
        ..configuration
    }
}

/// DMSt, page 8, and OLC, for 20 m with a retractable landing gear
const fn retractable_gear(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        dmst_index: Some(108.),
        olc_handicap: Some(108.),
        // C manual and Ce manual, page 5, and LBA 809 CT, page 4
        max_landing_gear_speed: Some(kmh(180.)),
        ..configuration
    }
}

/// The loading of all variants.
///
/// Janus manual and B manual, page 20, C manual, page 9, and Ce maintenance manual,
/// page 6.6.2. The CM and the CT use these arms too, because their fuselage also fits
/// the C.
const SEATS: Option<Seats> = Some(Seats::Tandem {
    front_arm: Some(mm(-1300.)),
    rear_arm: Some(mm(-190.)),
});

/// B manual, page 20, C manual, page 9, and Ce maintenance manual, page 6.6.2. The
/// Janus manual does not give the arm, and no available source gives it for the CM
/// and the CT.
const BAGGAGE_ARM: Option<Length> = Some(mm(1100.));

/// The holder at the nose wheel, which is an option. B manual, page 20. Technical
/// note 295-18 describes it for the B and the C (TN list, page 5).
const TRIM_BALLAST_B_C: Option<TrimBallast> = Some(TrimBallast {
    name: "Nose",
    max_mass: kg(3. * 3.65),
    piece_mass: Some(kg(3.65)),
    arm: Some(mm(-1900.)),
});

/// The holder below the front instrument panel. Ce manual, page 10. Some aircraft
/// also have a holder on the right side for three plates of 3.9 kg, with an arm of
/// -1755 mm. Both holders are options (page 30 bis).
const TRIM_BALLAST_CE: Option<TrimBallast> = Some(TrimBallast {
    name: "Nose",
    max_mass: kg(3. * 3.5),
    piece_mass: Some(kg(3.5)),
    arm: Some(mm(-1955.)),
});

const LOADING_C: Preset = Preset {
    seats: SEATS,
    baggage_arm: BAGGAGE_ARM,
    trim_ballast: TRIM_BALLAST_B_C,
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

// "Janus" is an alternative name of all variants, because it does not identify one
// of them in FlarmNet.
pub(crate) const FAMILY: Family = Family {
    name: "Janus",
    presets: &[
        Preset {
            id: "janus",
            name: "Janus",
            alternative_names: &["Janus A"],
            seats: SEATS,
            engine: Some(Engine::None),
            // The page numbers are valid for the Janus manual.
            typical_empty_mass: Some(kg(380.)),
            configurations: &[PresetConfiguration {
                // Water tanks are an option (LBA 295 Janus, page 5). They are empty,
                // because the manual does not mention them.
                water_tanks: None,
                // Page 3 (maximum speeds) and page 11 (switch speeds). Without technical
                // note 295-4, the certificate gives +12 instead of +10, and one more
                // setting, +4 (LBA 295 Janus, page 3). The manual gives the same speed
                // range for +6 and +10, so its lower end is the switch speed of +10. It
                // recommends +6 for turbulent thermals.
                flaps: flaps(
                    36.5 * WING_AREA_18M,
                    &[
                        flap("-7", Some(150.), 220.),
                        flap("-4", Some(120.), 220.),
                        flap("0", Some(90.), 220.),
                        flap("+6", None, 220.),
                        flap("+10", Some(80.), 170.),
                        flap("L", None, 170.),
                    ],
                ),
                // Page 4
                center_of_gravity_limits: center_of_gravity_limits(30., 300.),
                ..BASE_18M
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "janus-b",
            name: "Janus B",
            alternative_names: &["Janus"],
            seats: SEATS,
            baggage_arm: BAGGAGE_ARM,
            trim_ballast: TRIM_BALLAST_B_C,
            engine: Some(Engine::None),
            // The page numbers are valid for the B manual.
            typical_empty_mass: Some(kg(380.)),
            configurations: &[PresetConfiguration {
                // German B manual, page 9a
                water_tanks: Some(&[WaterTank {
                    name: "Wing",
                    capacity: liters(2. * 120.),
                    dump_time: None,
                    arm: None,
                }]),
                // Page 3 (maximum speeds) and page 11 (switch speeds)
                flaps: flaps(
                    36.5 * WING_AREA_18M,
                    &[
                        flap("-7", Some(150.), 220.),
                        flap("-4", Some(120.), 220.),
                        flap("0", Some(90.), 220.),
                        flap("+8", Some(80.), 220.),
                        flap("L", None, 140.),
                    ],
                ),
                // Page 4
                center_of_gravity_limits: center_of_gravity_limits(70., 300.),
                ..BASE_18M
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "janus-c",
            name: "Janus C",
            alternative_names: &["Janus", "Janus C FG"],
            typical_empty_mass: Some(kg(365.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(357),
                ..fixed_gear(JANUS_C)
            }],
            ..LOADING_C
        },
        // The C with the retractable landing gear of modification bulletin 295-21.
        Preset {
            id: "janus-c-rg",
            name: "Janus C RG",
            alternative_names: &["Janus", "Janus C"],
            typical_empty_mass: Some(kg(365.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(525),
                ..retractable_gear(JANUS_C)
            }],
            ..LOADING_C
        },
        // The DMSt list, the OLC list, and WeGlide do not contain the Ce. It uses the
        // values of the C with a retractable landing gear.
        Preset {
            id: "janus-ce",
            name: "Janus Ce",
            alternative_names: &["Janus"],
            trim_ballast: TRIM_BALLAST_CE,
            typical_empty_mass: Some(kg(365.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(525),
                // Page 37, flap +8. The table gives setting L only with extended
                // airbrakes.
                stall_speed: stall_speed(63., 470.),
                flaps: FLAPS_CE,
                // Page 12
                center_of_gravity_limits: center_of_gravity_limits(40., 270.),
                ..retractable_gear(base_20m(POLAR_20M_LOW))
            }],
            ..LOADING_C
        },
        Preset {
            id: "janus-cm",
            name: "Janus CM",
            alternative_names: &["Janus"],
            seats: SEATS,
            // The certificate permits a second holder for serial number 37 (LBA 809 CM,
            // page 7), but no available source gives the mass or the arm of the holders.
            trim_ballast: None,
            // LBA 809 CM, pages 2 and 3
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // LBA 809 CM, page 5: main tank and reserve tank minus unusable fuel.
                // Serial number 10 also has fuel tanks in the wing (page 6).
                capacity: Some(liters(30. + 14. - 1.)),
                consumption_per_hour: None,
                arm: None,
            }),
            typical_empty_mass: Some(kg(480.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(358),
                // LBA 809 CM, page 3, does not mention water tanks.
                water_tanks: None,
                ..fixed_gear(POWERED)
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "janus-ct",
            name: "Janus CT",
            alternative_names: &["Janus"],
            seats: SEATS,
            // The values of the Ce, which can have the fuselage of the CT. The CT can
            // have a second holder from serial number 10 (LBA 809 CT, page 6).
            trim_ballast: TRIM_BALLAST_CE,
            // LBA 809 CT, pages 2 and 3
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // LBA 809 CT, page 4: upper tank minus unusable fuel. Aircraft from
                // serial number 10 can have a lower tank of 14 L in addition to this tank
                // or in place of it (page 6). Serial numbers 1 to 5 have one tank with
                // 26 L of usable fuel.
                capacity: Some(liters(16. - 1.)),
                consumption_per_hour: None,
                // BGA CT sheet, for the tank of serial numbers 1 to 5. No source gives
                // the arm of the other tanks. The British Gliding Association (BGA)
                // made its data sheets from the manuals. They contain errors.
                arm: Some(mm(-470.)),
            }),
            configurations: &[PresetConfiguration {
                weglide_id: Some(527),
                // Aircraft from serial number 10 can have larger airbrakes (LBA 809 CT,
                // page 6). The certificate gives no limit for them.
                max_airbrake_speed: None,
                ..retractable_gear(POWERED)
            }],
            ..Preset::EMPTY
        },
    ],
};
