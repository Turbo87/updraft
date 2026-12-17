use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "ASW 20 manual": Flight and Operations Manual ASW 20, July 1977, with
//   technical note 30, April 1987
// - "L manual": Flight and Operations Manual ASW 20 L, February 1979, with
//   technical note 39-2, April 1998
// - "B manual" and "BL manual": Flight Manual ASW 20 B, June 1983, and Flight
//   Manual ASW 20 BL, October 1984. Only the pages of some technical notes were
//   available.
// - "B maintenance manual": Maintenance Manual ASW 20 B, June 1983. Only the pages
//   of some technical notes were available.
// - "BL maintenance manual": Maintenance Manual ASW 20 BL, October 1984, with
//   revisions to 1990
// - "C manual": Flight Manual ASW 20 C, December 1983. Only the pages of
//   technical notes 25, 27, and 37 were available.
// - "TN 18", "TN 19b", "TN 20b", "TN 28", and "TN 37": Technical notes of
//   Alexander Schleicher for the ASW 20. TN 28 (June 1986) permits the wings of
//   the C and the CL on the fuselage of the ASW 20 and the L. A page of TN 28 is
//   the page that it changes in the ASW 20 manual or the L manual.
// - "F manual": Manuel de vol ASW 20 F, edition 5, October 1992, revision 1. The
//   pages after page 4.2 were not available.
// - "FL manual": Manuel de vol ASW 20 FL, edition 3, April 1992, revision 1,
//   and page 2.4 of revision 2, January 2005
// - "German brochure": ASW 20, Alexander Schleicher, without a date
// - "English brochure": ASW 20 B, BL, C, and CL, Alexander Schleicher, with the
//   measurements of the Idaflieg of August 1985 and a press release of January
//   1986
// - "Web page": ASW 20 series, Alexander Schleicher, retrieved on 2026-12-13
// - "LBA 314": Type certificate data sheet LBA 314, issue 13, February 1997. Each
//   variant has its own sheet with its own page numbers.
// - "PSR description": PSR Jet System, PSR T01 KS engine and PSR R01 retraction
//   system, Draline, March 2015
// - "ASW 27-J installation": Einbau des PSR Jet Systems in die ASW27-J, Draline,
//   October 2013
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The ASW 20 and the L are one preset, because the L has the limits of the
// ASW 20 at 15 m (LBA 314, sheet L, page 3). The BL and the CL are separate from
// the B and the C, because their limits at 15 m are lower.
//
// The wings of the B, BL, C, and CL have the same geometry and airfoil. The B and
// the BL have more reinforcements (English brochure).
//
// Not in the presets:
//
// - The variants with the removable TOP engine, because no source gives a polar
//   with the engine
// - The F with winglets, because no certificate or manual was available

/// The polar of the ASW 20 with 15 m for the wing loading of 34 kg/m². Web page.
/// The F and the FL are licensed versions with the same wing.
const POLAR_15M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.60)),
        (kmh(130.), mps(1.02)),
        (kmh(170.), mps(1.83)),
    ],
    kg(34. * 10.5),
);

/// The polar of the C with 15 m. English brochure, measurement of 13 and 19 August
/// 1985. It is also valid for the B, BL, and CL, because they have the same wing
/// geometry.
const POLAR_C_15M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.59)),
        (kmh(130.), mps(1.00)),
        (kmh(170.), mps(1.73)),
    ],
    kg(374.),
);

/// The polar of the CL with 16.6 m. English brochure, measurement of 21 and 22
/// August 1985.
///
/// No source gives a polar of the BL, L, or FL with this span, so they use the
/// polar of the CL. The wings of the L and the FL have the same span and almost the
/// same area, but an older airfoil on the lower surface.
const POLAR_CL_16M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.54)),
        (kmh(130.), mps(0.99)),
        (kmh(170.), mps(1.79)),
    ],
    kg(378.),
);

/// The values that all variants share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // Flap 5 (ASW 20 manual, page 25, L manual, page 28), flaps 5 and 6 (FL
        // manual, page 6.4), and flap L (TN 28, page 25, and page 28 of the L
        // manual). The L manual, page 27, says that the speed is valid for both
        // spans. The F has the wing of the FL. The B, BL, C, and CL have the wing
        // of TN 28.
        stall_speed: Some(StallSpeed {
            speed: kmh(66.),
            mass: Some(kg(350.)),
        }),
        // ASW 20 manual, page 16, L manual, page 18, TN 19b and TN 20b, page 1, and FL
        // manual, page 4.3. The B has the wing and the maximum mass of the BL. The C
        // has the wing and the maximum mass of the aircraft in TN 28, page 16. The F
        // has the wing and the maximum mass of the FL.
        min_approach_speed: Some(kmh(90.)),
        // ASW 20 manual, page 18, L manual, page 19, F manual and FL manual, page 2.3,
        // and LBA 314, page 3, and page 4 of the sheet for the CL
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(240.),
            aft: mm(360.),
        })),
        ..PresetConfiguration::with_polar(polar)
    }
}

const fn span_15m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        name: Some("15 m"),
        weglide_id: Some(34),
        // Web page, B maintenance manual and BL maintenance manual, page 7, F manual
        // and FL manual, page 1.1
        wing_area: Some(m2(10.5)),
        // DMSt, page 3
        dmst_index: Some(110.),
        ..base(polar)
    }
}

const fn span_16m(wing_area: f64) -> PresetConfiguration {
    PresetConfiguration {
        id: "16m",
        name: Some("16.6 m"),
        weglide_id: Some(119),
        wing_area: Some(m2(wing_area)),
        // DMSt, page 2
        dmst_index: Some(112.),
        // OLC
        olc_handicap: Some(112.),
        ..base(POLAR_CL_16M)
    }
}

/// Adds winglets to a configuration with 15 m.
///
/// LBA 314, page 5, and TN 37 permit the winglets and give no other limits for
/// them. No source gives a polar or a stall speed with winglets, so these values
/// are the ones of the standard tips.
const fn winglets(configuration: PresetConfiguration, olc_handicap: f64) -> PresetConfiguration {
    PresetConfiguration {
        id: "winglets",
        name: Some("15 m winglets"),
        weglide_id: Some(512),
        // DMSt, page 3
        dmst_index: Some(111.),
        olc_handicap: Some(olc_handicap),
        ..configuration
    }
}

const fn vne(speed: f64) -> Option<Vne> {
    Some(Vne {
        speed: kmh(speed),
        constant_up_to: None,
        table: &[],
    })
}

/// The flap settings for a wing loading of 33 kg/m².
const fn flaps(wing_area: f64, settings: &'static [FlapSetting]) -> Option<Flaps> {
    Some(Flaps::Settings {
        reference_mass: Some(kg(33. * wing_area)),
        settings,
    })
}

const fn flap(name: &'static str, switch_speed: f64, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: Some(kmh(switch_speed)),
        max_speed: Some(kmh(max_speed)),
    }
}

const fn landing_flap(name: &'static str, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: Some(kmh(max_speed)),
    }
}

/// The ASW 20 and the L.
///
/// ASW 20 manual, page 8a, and L manual, page 9a (switch speeds), and ASW 20
/// manual, page 16, and L manual, page 17 (maximum speeds). The L manual, page
/// 9, says that the switch speeds are valid for both spans. The wing has one more
/// position without a name between 4 and 5.
const fn asw_20_flap_settings(max_speed: f64) -> [FlapSetting; 5] {
    [
        flap("1", 132., max_speed),
        flap("2", 108., 200.),
        flap("3", 79., 200.),
        flap("4", 70., 160.),
        landing_flap("5", 120.),
    ]
}

/// The B, BL, C, and CL.
///
/// TN 28, page 8, and page 9 of the L manual (switch speeds for the wings of the
/// C and the CL), and LBA 314, page 3 (maximum speeds).
const fn asw_20_bc_flap_settings(max_speeds: [f64; 4]) -> [FlapSetting; 5] {
    let [first, second_and_third, fourth, landing] = max_speeds;
    [
        flap("1", 165., first),
        flap("2", 114., second_and_third),
        flap("3", 85., second_and_third),
        flap("4", 70., fourth),
        landing_flap("L", landing),
    ]
}

/// The F and the FL.
///
/// FL manual, page 6.2 (switch speeds), and F manual and FL manual, page 2.1
/// (maximum speeds). Page 6.2 of the F manual was not available. The F has the wing
/// of the FL.
const fn asw_20_f_flap_settings(max_speed: f64) -> [FlapSetting; 6] {
    [
        flap("1", 160., max_speed),
        flap("2", 130., 200.),
        flap("3", 87., 200.),
        flap("4", 72., 130.),
        landing_flap("5", 120.),
        landing_flap("6", 120.),
    ]
}

/// The ASW 20 and the L with 15 m.
const ASW_20_15M: PresetConfiguration = PresetConfiguration {
    // OLC
    olc_handicap: Some(110.),
    // ASW 20 manual, page 17, and L manual, page 19
    max_takeoff_mass: Some(kg(454.)),
    // ASW 20 manual, page 33, and L manual, pages 37 and 38. The dump time is the
    // upper limit in the manuals. Each tank has its own lever.
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(2. * 60.),
        dump_time: Some(seconds(120)),
        arm: None,
    }]),
    // ASW 20 manual, page 16, and L manual, page 17
    vra: Some(kmh(180.)),
    va: Some(kmh(175.)),
    max_winch_launch_speed: Some(kmh(120.)),
    max_aerotow_speed: Some(kmh(175.)),
    max_landing_gear_speed: Some(kmh(175.)),
    // ASW 20 manual, page 17
    vne: Some(Vne {
        speed: kmh(265.),
        constant_up_to: Some(meters(3000.)),
        table: &[
            (meters(5000.), kmh(240.)),
            (meters(7000.), kmh(215.)),
            (meters(9000.), kmh(195.)),
            (meters(11000.), kmh(170.)),
            (meters(13000.), kmh(145.)),
        ],
    }),
    // German brochure
    max_airbrake_speed: Some(kmh(265.)),
    flaps: flaps(10.5, &asw_20_flap_settings(265.)),
    ..span_15m(POLAR_15M)
};

/// The L with 16.6 m. No source gives the airbrake speed for this span.
const ASW_20_16M: PresetConfiguration = PresetConfiguration {
    // L manual, page 19
    max_takeoff_mass: Some(kg(380.)),
    // L manual, page 19, and LBA 314, page 5, do not permit water with this span.
    water_tanks: Some(&[]),
    // L manual, page 17
    vra: Some(kmh(165.)),
    va: Some(kmh(160.)),
    max_winch_launch_speed: Some(kmh(120.)),
    max_aerotow_speed: Some(kmh(160.)),
    max_landing_gear_speed: Some(kmh(160.)),
    // L manual, page 18
    vne: Some(Vne {
        speed: kmh(250.),
        constant_up_to: Some(meters(3000.)),
        table: &[
            (meters(5000.), kmh(225.)),
            (meters(7000.), kmh(200.)),
            (meters(9000.), kmh(180.)),
            (meters(11000.), kmh(155.)),
            (meters(13000.), kmh(135.)),
        ],
    }),
    flaps: flaps(11.05, &asw_20_flap_settings(250.)),
    // Web page
    ..span_16m(11.05)
};

/// B maintenance manual and BL maintenance manual, page 18 (capacity), and BL
/// maintenance manual, page 26 (arm). The B and the BL have the same tanks (BL
/// maintenance manual, page 8).
const fn asw_20_b_tank(capacity: f64) -> WaterTank {
    WaterTank {
        name: "Wing",
        capacity: liters(capacity),
        dump_time: None,
        arm: Some(mm(240.)),
    }
}

const ASW_20_B: PresetConfiguration = PresetConfiguration {
    // OLC
    olc_handicap: Some(111.),
    // B manual, page 15
    max_takeoff_mass: Some(kg(525.)),
    water_tanks: Some(&[asw_20_b_tank(150.)]),
    // LBA 314, page 3
    vra: Some(kmh(190.)),
    va: Some(kmh(190.)),
    max_winch_launch_speed: Some(kmh(130.)),
    max_aerotow_speed: Some(kmh(190.)),
    max_landing_gear_speed: Some(kmh(190.)),
    // LBA 314, page 3, as the maximum speed for flap 1
    vne: vne(280.),
    // B manual, pages 7 and 8: the airbrakes can be used in the entire speed range.
    // The English brochure gives 151 kt.
    max_airbrake_speed: Some(kmh(280.)),
    flaps: flaps(10.5, &asw_20_bc_flap_settings([280., 220., 170., 130.])),
    ..span_15m(POLAR_C_15M)
};

/// The limits of the BL for both spans. LBA 314, page 3.
///
/// EASA.A.603, issue 01, for the aircraft with the TOP engine, gives lower speeds
/// for 16.6 m, for example 250 km/h for V<sub>NE</sub>. The English brochure gives
/// 135 kt. The BL manual, page 15, and
/// TN 19b, page 1, agree with LBA 314. The airbrake speed is empty, because the
/// manufacturer gives it only for the B.
const fn asw_20_bl(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        vra: Some(kmh(170.)),
        va: Some(kmh(170.)),
        max_winch_launch_speed: Some(kmh(130.)),
        max_aerotow_speed: Some(kmh(170.)),
        max_landing_gear_speed: Some(kmh(170.)),
        // The maximum speed for flap 1
        vne: vne(265.),
        ..configuration
    }
}

const ASW_20_BL_15M: PresetConfiguration = PresetConfiguration {
    // OLC, entry of the B. The entry of the BL has the same value as the entry
    // "ASW 20 16,6m", so it is for that span.
    olc_handicap: Some(111.),
    // BL manual, page 15
    max_takeoff_mass: Some(kg(525.)),
    water_tanks: Some(&[asw_20_b_tank(150.)]),
    flaps: flaps(10.5, &asw_20_bc_flap_settings([265., 200., 160., 120.])),
    ..asw_20_bl(span_15m(POLAR_C_15M))
};

const ASW_20_BL_16M: PresetConfiguration = PresetConfiguration {
    // BL manual, page 15a
    max_takeoff_mass: Some(kg(430.)),
    // BL manual, page 15a. This is the permitted amount. The tanks are the same as
    // for 15 m. The English brochure gives 110.3 lb, and EASA.A.603, issue 01, does
    // not permit water with this span.
    water_tanks: Some(&[asw_20_b_tank(100.)]),
    flaps: flaps(11.013, &asw_20_bc_flap_settings([265., 200., 160., 120.])),
    // BL maintenance manual, page 7
    ..asw_20_bl(span_16m(11.013))
};

/// Web page. The English brochure gives 265 lb for the C and no water for the CL
/// with 16.6 m. EASA.A.603, issue 01, for the aircraft with the TOP engine, also
/// does not permit water with this span, but LBA 314 has no such limit for the CL.
const fn asw_20_c_tank(capacity: f64) -> WaterTank {
    WaterTank {
        name: "Wing",
        capacity: liters(capacity),
        dump_time: None,
        arm: None,
    }
}

const ASW_20_C: PresetConfiguration = PresetConfiguration {
    // OLC
    olc_handicap: Some(111.),
    // LBA 314, page 3
    max_takeoff_mass: Some(kg(454.)),
    water_tanks: Some(&[asw_20_c_tank(110.)]),
    // LBA 314, page 3
    vra: Some(kmh(180.)),
    va: Some(kmh(175.)),
    max_winch_launch_speed: Some(kmh(120.)),
    max_aerotow_speed: Some(kmh(175.)),
    max_landing_gear_speed: Some(kmh(175.)),
    // LBA 314, page 3, as the maximum speed for flap 1
    vne: vne(265.),
    // English brochure
    max_airbrake_speed: Some(kt(143.)),
    flaps: flaps(10.5, &asw_20_bc_flap_settings([265., 200., 160., 120.])),
    ..span_15m(POLAR_C_15M)
};

/// The limits of the CL for both spans. LBA 314, page 3. The airbrake speed is
/// empty, because the manufacturer gives it only for the C.
const fn asw_20_cl(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        vra: Some(kmh(165.)),
        va: Some(kmh(160.)),
        max_winch_launch_speed: Some(kmh(120.)),
        max_aerotow_speed: Some(kmh(160.)),
        max_landing_gear_speed: Some(kmh(160.)),
        // The maximum speed for flap 1
        vne: vne(250.),
        ..configuration
    }
}

const ASW_20_CL_15M: PresetConfiguration = PresetConfiguration {
    // OLC, entry of the C. The entry of the CL has the same value as the entry
    // "ASW 20 16,6m", so it is for that span.
    olc_handicap: Some(111.),
    // LBA 314, page 3
    max_takeoff_mass: Some(kg(454.)),
    water_tanks: Some(&[asw_20_c_tank(110.)]),
    flaps: flaps(10.5, &asw_20_bc_flap_settings([250., 200., 160., 120.])),
    ..asw_20_cl(span_15m(POLAR_C_15M))
};

const ASW_20_CL_16M: PresetConfiguration = PresetConfiguration {
    // LBA 314, page 3
    max_takeoff_mass: Some(kg(380.)),
    water_tanks: Some(&[asw_20_c_tank(50.)]),
    flaps: flaps(11.013, &asw_20_bc_flap_settings([250., 200., 160., 120.])),
    // BL maintenance manual, page 7. The CL has the same outer wings (TN 19b and
    // TN 20b, page 1).
    ..asw_20_cl(span_16m(11.013))
};

/// The F. The manual gives neither V<sub>A</sub> nor the capacity of the optional
/// water tanks.
const ASW_20_F: PresetConfiguration = PresetConfiguration {
    name: None,
    // OLC
    olc_handicap: Some(110.),
    // F manual, page 2.2
    max_takeoff_mass: Some(kg(454.)),
    // F manual, page 2.1
    vra: Some(kmh(175.)),
    max_aerotow_speed: Some(kmh(170.)),
    max_landing_gear_speed: Some(kmh(170.)),
    vne: vne(265.),
    max_airbrake_speed: Some(kmh(265.)),
    // F manual, page 2.4. Page 2.1 gives 125 km/h.
    max_winch_launch_speed: Some(kmh(120.)),
    flaps: flaps(10.5, &asw_20_f_flap_settings(265.)),
    ..span_15m(POLAR_15M)
};

/// The limits of the FL that do not depend on the tips. FL manual, page 2.1.
const fn asw_20_fl(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        vra: Some(kmh(160.)),
        va: Some(kmh(160.)),
        max_winch_launch_speed: Some(kmh(120.)),
        max_aerotow_speed: Some(kmh(160.)),
        max_landing_gear_speed: Some(kmh(160.)),
        ..configuration
    }
}

/// The FL with 15 m. The manual gives no capacity of the optional water tanks.
const ASW_20_FL_15M: PresetConfiguration = PresetConfiguration {
    // OLC, entry of the F. The entry of the FL has the same value as the entry
    // "ASW 20 16,6m", so it is for that span.
    olc_handicap: Some(110.),
    // FL manual, page 2.2
    max_takeoff_mass: Some(kg(454.)),
    // FL manual, page 2.1
    vne: vne(250.),
    max_airbrake_speed: Some(kmh(250.)),
    flaps: flaps(10.5, &asw_20_f_flap_settings(250.)),
    ..asw_20_fl(span_15m(POLAR_15M))
};

/// The FL with the winglets of the manufacturer ("pennes"), which have lower
/// limits.
const ASW_20_FL_WINGLETS: PresetConfiguration = PresetConfiguration {
    // FL manual, page 2.1
    vne: vne(220.),
    max_airbrake_speed: Some(kmh(220.)),
    flaps: flaps(10.5, &asw_20_f_flap_settings(220.)),
    // OLC, as "ASW 20 FLP"
    ..winglets(ASW_20_FL_15M, 113.)
};

/// The FL with 16.6 m.
///
/// The maximum mass is empty. The manual, page 2.2, gives 454 kg and does not name
/// a span, but the L has a limit of 380 kg with this span.
const ASW_20_FL_16M: PresetConfiguration = PresetConfiguration {
    // FL manual, page 2.4, does not permit water with this span.
    water_tanks: Some(&[]),
    // FL manual, page 2.1
    vne: vne(250.),
    max_airbrake_speed: Some(kmh(250.)),
    flaps: flaps(11.0514, &asw_20_f_flap_settings(250.)),
    // FL manual, page 1.1
    ..asw_20_fl(span_16m(11.0514))
};

/// Keeps only the values of a regular variant that the jet retrofit does not
/// change. The retracted engine does not change the aerodynamics.
const fn jet(
    configuration: PresetConfiguration,
    weglide_id: u32,
    olc_handicap: f64,
) -> PresetConfiguration {
    PresetConfiguration {
        id: configuration.id,
        name: configuration.name,
        weglide_id: Some(weglide_id),
        wing_area: configuration.wing_area,
        dmst_index: configuration.dmst_index,
        olc_handicap: Some(olc_handicap),
        stall_speed: configuration.stall_speed,
        ..PresetConfiguration::with_polar(configuration.polar)
    }
}

/// The loading of all variants.
const LOADING: Preset = Preset {
    // B maintenance manual and BL maintenance manual, page 30, for a load of 87 kg.
    // The arm is -625 mm for 65 kg and -550 mm for 115 kg (ASW 20 manual, page 30a,
    // L manual, page 34, B manual, page 19, and BL maintenance manual, page 26).
    //
    // TN 18 permits the fuselage of the C on the ASW 20 and the L and does not change
    // these arms. The F and the FL have the same fuselage as the ASW 20. The FL
    // manual, page 6.1, has the same center of gravity diagram as the L manual, page
    // 48.
    seats: Some(Seats::One {
        arm: Some(mm(-592.)),
    }),
    // BL maintenance manual, page 26. The compartment is a part of the same fuselage.
    baggage_arm: Some(mm(190.)),
    // ASW 20 manual, pages 20b and 20c, L manual, page 23, and F manual and FL
    // manual, page 2.3. TN 18 does not change the number of weights for the fuselage
    // of the C. The weights are an option.
    //
    // The arm comes from the BL maintenance manual, page 26. The weights are in front
    // of the rudder pedals in all variants.
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(7.),
        piece_mass: Some(kg(1.)),
        arm: Some(mm(-1880.)),
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "ASW 20",
    presets: &[
        Preset {
            id: "asw-20",
            name: "ASW 20",
            alternative_names: &["ASW 20 A", "ASW 20 L"],
            // OLC
            typical_empty_mass: Some(kg(260.)),
            configurations: &[ASW_20_15M, winglets(ASW_20_15M, 111.), ASW_20_16M],
            ..LOADING
        },
        Preset {
            id: "asw-20-b",
            name: "ASW 20 B",
            // OLC
            typical_empty_mass: Some(kg(260.)),
            configurations: &[ASW_20_B, winglets(ASW_20_B, 112.)],
            ..LOADING
        },
        Preset {
            id: "asw-20-bl",
            name: "ASW 20 BL",
            // OLC
            typical_empty_mass: Some(kg(260.)),
            configurations: &[ASW_20_BL_15M, winglets(ASW_20_BL_15M, 112.), ASW_20_BL_16M],
            ..LOADING
        },
        Preset {
            id: "asw-20-c",
            name: "ASW 20 C",
            // OLC
            typical_empty_mass: Some(kg(260.)),
            configurations: &[ASW_20_C, winglets(ASW_20_C, 112.)],
            ..LOADING
        },
        Preset {
            id: "asw-20-cl",
            name: "ASW 20 CL",
            // OLC
            typical_empty_mass: Some(kg(260.)),
            configurations: &[ASW_20_CL_15M, winglets(ASW_20_CL_15M, 112.), ASW_20_CL_16M],
            ..LOADING
        },
        Preset {
            id: "asw-20-f",
            name: "ASW 20 F",
            typical_empty_mass: Some(kg(260.)),
            configurations: &[ASW_20_F],
            ..LOADING
        },
        Preset {
            id: "asw-20-fl",
            name: "ASW 20 FL",
            typical_empty_mass: Some(kg(260.)),
            configurations: &[ASW_20_FL_15M, ASW_20_FL_WINGLETS, ASW_20_FL_16M],
            ..LOADING
        },
        // A conversion of the L, B, BL, C, or CL (EASA STC 10059265). The flight
        // manual supplement was not available. The masses, speed limits, flaps, water
        // tanks, and center of gravity limits are empty, because they depend on the
        // converted variant and the supplement.
        //
        // The 15 m polar is the one of the ASW 20 and the L, because the OLC list gives
        // the jet the handicap of the ASW 20 and not the higher one of the B and the C.
        // For the same reason, the wing area with 16.6 m is the one of the L.
        Preset {
            id: "asw-20-j",
            name: "ASW 20-J",
            alternative_names: &["ASW 20 BL-J", "ASW 20 CL-J"],
            seats: LOADING.seats,
            engine: Some(Engine::Sustainer(Drive::Jet)),
            fuel: Some(Fuel {
                capacity: None,
                // PSR description, pages 2 and 3: 480 g/min at maximum continuous speed.
                // The density of 0.8 kg/L comes from "ASW 27-J installation", page 2. The
                // consumption is 48 L/h at maximum speed, which is limited to 5 minutes.
                consumption_per_hour: Some(liters(0.48 * 60. / 0.8)),
                arm: None,
            }),
            // OLC
            configurations: &[
                jet(ASW_20_15M, 529, 110.),
                jet(winglets(ASW_20_15M, 111.), 530, 111.),
                jet(ASW_20_16M, 564, 112.),
            ],
            ..Preset::EMPTY
        },
    ],
};
