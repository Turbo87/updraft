use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, FlapSetting, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};
use updraft_units::{Length, Speed};

// Sources:
//
// - "EASA.A.241": Type certificate data sheet EASA.A.241, issue 06, October 2025
// - "LBA 276": the LBA data sheet 276 for the Kestrel, issue 5, June 1990
// - "G20EU": FAA type certificate data sheet G20EU for the Kestrel, April 1971
// - "Glasfaser-Flugzeug-Service": the page about the Kestrel on the website of
//   Glasfaser-Flugzeug-Service, which supports the type, retrieved 2026-12-15
// - "EASA.SAS.A.089": Specific airworthiness specification EASA.SAS.A.089 for the
//   Slingsby T.59D, issue 02, January 2009
// - "G27EU": FAA type certificate data sheet G27EU for the Slingsby T.59D, revision 1,
//   March 2012
// - "BGA 17 sheet" and "BGA 19 sheet": BGA glider data sheets Kestrel 17 (T.59A & E),
//   September 2006, and Kestrel 19 (T.59 C, D & F), September 2007. The British Gliding
//   Association (BGA) made them from the Pilot's Notes of Slingsby of 1973.
// - "Advertisement": advertisement of Slingsby Sailplanes for the 19 m Kestrel, Sailplane
//   & Gliding, August 1971, pages 300 and 301
// - "Piggott": A. D. Piggott, Pilot's Notes for the Kestrel 19, Sailplane & Gliding,
//   April 1973, pages 120 to 125
// - "S&G 1975": table of current sailplanes, Sailplane & Gliding, February 1975,
//   page 25
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing, 500 mm from the center line.
// EASA.SAS.A.089 and G27EU give only the leading edge at the root, but the BGA 19 sheet
// has the same limits and the same arm of the pilot, and gives the 500 mm.
//
// The flight manual of the Kestrel and the Pilot's Notes of Slingsby were not available.
// No source gives a VNE that decreases with altitude.
//
// Slingsby built the Kestrel under license. The 17 m variant has its own preset, because
// it has a lower VNE and a higher maximum mass than the Kestrel of Glasflügel. The DMSt
// list, the OLC list, and WeGlide also distinguish them. The T.59D has 19 m. WeGlide also
// has a "Kestrel 19m" of Glasflügel (437), but EASA.A.241 permits only 17 m.
//
// The winglets of technical note 401-32 for the Kestrel have no configuration, because the
// DMSt list, the OLC list, and WeGlide do not have them. EASA.A.241, page 41, permits them
// without other limits.
//
// The T.59E has no preset, because the BGA 17 sheet gives the same values for the T.59A and
// the T.59E. The same is true for the T.59C and the T.59F, which are in the BGA 19 sheet
// together with the T.59D. The T.59C has a carbon spar.
//
// The BGA sheets also give a limit of 70 kt for the half landing flap. It is missing here,
// because the certificates do not have this setting.
//
// The T.59H and the T.59J with 22 m are missing, because no source gives a complete polar.
// S&G 1975 has only the minimum sink rate and the best glide ratio. The Glasflügel 604,
// also known as Kestrel 604, is missing, because it is a separate type with its own
// certification (EASA.A.241, page 42).

/// Glasfaser-Flugzeug-Service
const WING_AREA_17M: f64 = 11.58;

/// The values that both variants with 17 m share, because they have the same wing.
const SPAN_17M: PresetConfiguration = PresetConfiguration {
    id: "default",
    // DMSt, page 2
    dmst_index: Some(110.),
    // OLC
    olc_handicap: Some(110.),
    wing_area: Some(m2(WING_AREA_17M)),
    // Glasfaser-Flugzeug-Service, which gives no mass and no flap setting
    stall_speed: Some(StallSpeed {
        speed: kmh(62.),
        mass: None,
    }),
    // Glasfaser-Flugzeug-Service, diagram of Glasflügel with the curves for 350 and 400 kg.
    // The sink rates come from the curve with the glide ratio, which is 43.2, 34.2, and 24.3
    // at these speeds. The curve with the sink rate is 0.07 m/s higher at 170 km/h. The
    // quadratic curve has a best glide ratio of 43.2, and the diagram has 43.3.
    //
    // Flight tests gave a lower best glide ratio: 38 for an early aircraft (P. Bikle,
    // Sailplane Performance Measured in Flight, OSTIV congress 1970, page 29), and 40
    // (R. Fortescue, Measured Glider Performance, Sailplane & Gliding, December 1974, page
    // 275). At 96 kt, the second test agrees with the diagram. From 80 to 100 kt, the sink
    // rates of the first test are 5 to 8 % higher. The preset uses the diagram, because the
    // polar of the T.59D also comes from the manufacturer.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.579)),
            (kmh(130.), mps(1.056)),
            (kmh(170.), mps(1.943)),
        ],
        kg(350.),
    ))
};

const fn flaps(settings: &'static [FlapSetting; 6]) -> Option<Flaps> {
    Some(Flaps::Settings {
        reference_mass: None,
        settings,
    })
}

/// A flap setting without a recommended speed range.
const fn flap(name: &'static str, max_speed: Speed) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: Some(max_speed),
    }
}

const fn vne(speed: Speed) -> Option<Vne> {
    Some(Vne {
        speed,
        constant_up_to: None,
        table: &[],
    })
}

const fn center_of_gravity_limits(forward: Length, aft: Length) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward,
        aft,
    }))
}

const fn inches(value: f64) -> Length {
    mm(value * 25.4)
}

const fn water_tanks(tanks: &'static [WaterTank; 1]) -> Option<&'static [WaterTank]> {
    Some(tanks)
}

const fn wing_tank(capacity: f64) -> WaterTank {
    WaterTank {
        name: "Wing",
        capacity: liters(capacity),
        dump_time: None,
        arm: None,
    }
}

const KESTREL: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(123),
    // EASA.A.241, page 40, and LBA 276, page 3. Only EASA.A.241 gives VRA.
    max_takeoff_mass: Some(kg(400.)),
    vra: Some(kmh(150.)),
    va: Some(kmh(150.)),
    vne: vne(kmh(250.)),
    max_winch_launch_speed: Some(kmh(130.)),
    max_aerotow_speed: Some(kmh(150.)),
    flaps: flaps(
        const {
            &[
                flap("-2", kmh(250.)),
                flap("-1", kmh(250.)),
                flap("0", kmh(200.)),
                flap("+1", kmh(200.)),
                flap("+2", kmh(150.)),
                flap("L", kmh(120.)),
            ]
        },
    ),
    // G20EU, page 1, which gives 135 kt for the airbrakes and for VNE
    max_airbrake_speed: Some(kmh(250.)),
    // G20EU, page 1, which gives 110 lb. Glasfaser-Flugzeug-Service gives a maximum ballast
    // of about 20 kg, but does not say for which load.
    water_tanks: water_tanks(const { &[wing_tank(50.)] }),
    // EASA.A.241, page 41, and LBA 276, page 3
    center_of_gravity_limits: center_of_gravity_limits(mm(287.), mm(379.)),
    ..SPAN_17M
};

const T59A: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(521),
    // BGA 17 sheet. It is the only available source for the limits of this variant.
    max_takeoff_mass: Some(lb(900.)),
    vra: Some(kt(105.)),
    vne: vne(kt(117.)),
    max_winch_launch_speed: Some(kt(70.)),
    max_aerotow_speed: Some(kt(81.)),
    max_landing_gear_speed: Some(kt(105.)),
    max_airbrake_speed: Some(kt(117.)),
    flaps: flaps(
        const {
            &[
                flap("-2", kt(117.)),
                flap("-1", kt(117.)),
                flap("0", kt(108.)),
                flap("+1", kt(108.)),
                flap("+2", kt(81.)),
                flap("L", kt(65.)),
            ]
        },
    ),
    water_tanks: water_tanks(const { &[wing_tank(73.)] }),
    center_of_gravity_limits: center_of_gravity_limits(inches(11.21), inches(14.93)),
    ..SPAN_17M
};

/// The T.59D.
///
/// Aircraft of series 2 have an anti-balance tab on the elevator (EASA.SAS.A.089, page 1),
/// which is also a modification for other aircraft (Piggott, page 125). The tab changes the
/// aft center of gravity limit and the limits of three flap settings. The BGA 19 sheet gives
/// these flap limits also for series 3 and 4. The preset has the lower value of each limit,
/// so it is valid with and without the tab.
const T59D: PresetConfiguration = PresetConfiguration {
    id: "default",
    weglide_id: Some(522),
    // DMSt, page 1
    dmst_index: Some(112.),
    // OLC
    olc_handicap: Some(112.),
    // Advertisement, which gives 138 ft²
    wing_area: Some(m2(138. * 0.3048 * 0.3048)),
    // EASA.SAS.A.089, page 2, and G27EU, page 1. The BGA 19 sheet gives 1245 lb for series 4,
    // but EASA.SAS.A.089 covers only series 1 and 2.
    max_takeoff_mass: Some(lb(1040.)),
    // Piggott, page 123, with the landing flap and without airbrakes. The article gives no
    // mass.
    stall_speed: Some(StallSpeed {
        speed: kt(35.),
        mass: None,
    }),
    // Piggott, page 125, which gives a range from 50 to 55 kt
    min_approach_speed: Some(kt(50.)),
    // EASA.SAS.A.089, page 2, and G27EU, page 1. Both give no VA.
    vra: Some(kt(105.)),
    vne: vne(kt(135.)),
    max_winch_launch_speed: Some(kt(70.)),
    max_aerotow_speed: Some(kt(81.)),
    max_airbrake_speed: Some(kt(135.)),
    // BGA 19 sheet
    max_landing_gear_speed: Some(kt(105.)),
    // EASA.SAS.A.089, page 2 (limits with the tab). Without the tab, the limit is 108 kt for
    // 0 and +1, and 81 kt for +2.
    //
    // Piggott, page 122 (switch speeds). The manufacturer recommends 0 from 50 to 55 kt,
    // the positive settings below, and the negative settings above.
    flaps: flaps(
        const {
            &[
                flap("-2", kt(135.)),
                FlapSetting {
                    switch_speed: Some(kt(55.)),
                    ..flap("-1", kt(135.))
                },
                FlapSetting {
                    switch_speed: Some(kt(50.)),
                    ..flap("0", kt(100.))
                },
                flap("+1", kt(100.)),
                flap("+2", kt(70.)),
                flap("L", kt(65.)),
            ]
        },
    ),
    // BGA 19 sheet, which gives 160 lb as the size of the tank. S&G 1975 gives 63.6 kg.
    water_tanks: water_tanks(const { &[wing_tank(73.)] }),
    // EASA.SAS.A.089, page 2 (limits without the tab), and G27EU, page 1. With the tab, the
    // aft limit is 15.83 in.
    center_of_gravity_limits: center_of_gravity_limits(inches(11.5), inches(14.76)),
    // S&G 1975 (minimum sink rate) and advertisement (glide ratios of 44 at 48 kt and 27 at
    // 90 kt for 880 lb). S&G 1975 gives no mass. No source has a curve or a table. The
    // quadratic curve has a best glide ratio of 44.4 at 95 km/h, and S&G 1975 gives 44 at
    // 97 km/h.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(74.), mps(0.52)),
            (kt(48.), kt(48. / 44.)),
            (kt(90.), kt(90. / 27.)),
        ],
        lb(880.),
    ))
};

/// The values that all presets share. EASA.A.241, pages 40 and 41, EASA.SAS.A.089,
/// page 2, and BGA 17 sheet. They describe no engine.
const SAILPLANE: Preset = Preset {
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "Kestrel",
    presets: &[
        Preset {
            id: "kestrel-17m",
            name: "Kestrel 17m",
            alternative_names: &[
                "Glasflügel 401",
                "Glasfluegel 401",
                "Glasflügel 401 Kestrel",
                "Glasfluegel 401 Kestrel",
                "Kestrel 401",
                "Kestrel H 401",
                "H 401",
            ],
            // No available source gives the arm of the pilot.
            seats: Some(Seats::One { arm: None }),
            typical_empty_mass: Some(kg(260.)),
            configurations: &[KESTREL],
            ..SAILPLANE
        },
        Preset {
            id: "slingsby-t-59a",
            name: "Slingsby T.59A Kestrel 17m",
            alternative_names: &[
                "Slingsby T.59A",
                "Slingsby T.59",
                "T.59A",
                "T.59E",
                "T.59 Kestrel",
            ],
            // BGA 17 sheet
            seats: Some(Seats::One {
                arm: Some(inches(-17.5)),
            }),
            configurations: &[T59A],
            ..SAILPLANE
        },
        Preset {
            id: "slingsby-t-59d",
            name: "Slingsby T.59D Kestrel 19m",
            alternative_names: &[
                "Slingsby T.59D",
                "Slingsby T.59D Kestrel",
                "Slingsby Kestrel T.59D",
                "Slingsby T.59",
                "T.59D",
                "T.59D Kestrel",
                "T.59C",
                "T.59F",
                "T.59 Kestrel",
            ],
            // G27EU, page 2, and BGA 19 sheet
            seats: Some(Seats::One {
                arm: Some(inches(-17.2)),
            }),
            configurations: &[T59D],
            ..SAILPLANE
        },
    ],
};
