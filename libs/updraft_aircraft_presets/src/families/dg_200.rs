use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, FlapSetting, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "Flight manual": Flight Manual DG-200/17, June 1980, with changes up to technical
//   note 323/12, January 2001. It also contains the pages of the DG-200 manual that
//   are valid for both variants.
// - "Maintenance manual": Maintenance Manual DG-200/17, English edition, with pages from
//   January 1978 to October 1996. It also contains pages of the DG-200 manual.
// - "Hungarian manual": Hungarian edition of the flight manual DG-200, with changes up
//   to technical note 323/15, April 2007
// - "Brochure": Die neue DG-202, Glaser-Dirks Flugzeugbau, 1980
// - "TN 323/2": Technical note 323/2, January 1981, changes for the Netherlands
// - "Type overview": table of all DG types, DG Flugzeugbau, data until December 2005
// - "EASA.A.239": Type certificate data sheet EASA.A.239, issue 11, November 2025
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-14, which has no page numbers
//
// A page number without the name of a document is valid for the flight manual.
//
// The flight manual of the DG-200/17C, October 1980, was not available. EASA.A.239, pages
// 32 and 33, gives its limits. TN 323/2 and the change list in technical note 323/10 show
// that its manual also contains some common pages, for example pages 6, 7, and 28. The
// stall speed (page 18), the approach speed (page 20), and the dump rate (page 21) come
// from pages that these notes do not mention.
//
// DG-202 is a sales name of improved aircraft (type overview, page 2) and exists for all
// variants (brochure, page 1). The brochure announces 480 kg with 15 m also for the
// DG-202/17 with glass fiber wings, but EASA.A.239, page 29, gives 450 kg.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The DG-200 Acroracer with a span of 13 m has no preset. Only one aircraft exists (type
// overview, page 1), and no source gives a polar for it.

/// The area of the wing in m², which converts the wing loadings to masses.
/// Page 17/4, and EASA.A.239, pages 24, 28, and 32.
const AREA_15M: f64 = 10.;
const AREA_17M: f64 = 10.57;

/// The values that all variants and both spans share.
///
/// The speed limits are also in EASA.A.239, pages 25, 29, and 33, except the
/// V<sub>NE</sub> above 2000 m.
const fn base(polar: Polar, wing_area: f64) -> PresetConfiguration {
    PresetConfiguration {
        wing_area: Some(m2(wing_area)),
        // Page 17/8, and EASA.A.239, pages 25, 29, and 33
        max_takeoff_mass: Some(kg(450.)),
        // Page 18, for the wing loading of 36 kg/m² and flap setting L
        stall_speed: Some(StallSpeed {
            speed: kmh(65.),
            mass: Some(kg(36. * wing_area)),
        }),
        // Pages 6 and 20
        min_approach_speed: Some(kmh(90.)),
        // Page 7. The table gives slightly lower speeds than a constant true airspeed. TN
        // 323/2 changes the limit to 255 km/h for aircraft that were delivered to the
        // Netherlands, from serial number 2-130.
        vne: Some(Vne {
            speed: kmh(270.),
            constant_up_to: Some(meters(2000.)),
            table: const {
                &[
                    (meters(3000.), kmh(256.)),
                    (meters(4000.), kmh(243.)),
                    (meters(5000.), kmh(230.)),
                    (meters(6000.), kmh(218.)),
                ]
            },
        }),
        vra: Some(kmh(190.)),
        va: Some(kmh(190.)),
        max_winch_launch_speed: Some(kmh(130.)),
        max_aerotow_speed: Some(kmh(190.)),
        max_landing_gear_speed: Some(kmh(190.)),
        flaps: Some(Flaps::Settings {
            // Page 28, for the wing loading of 36 kg/m²
            reference_mass: Some(kg(36. * wing_area)),
            settings: FLAP_SETTINGS,
        }),
        // Page 17/8, and EASA.A.239, pages 25, 29, and 33
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(230.),
            aft: mm(385.),
        })),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// Pages 6 and 7 (maximum speeds), pages 26 and 28 (settings), and page 28
/// (switch speeds).
///
/// The manual gives no lower end for setting +8 and no range for the settings +4, +6, L1,
/// and L2. Page 7 gives the limit of 190 km/h only for +4 and +8. The limit for +6, which is
/// between them, is the end of the white arc (page 6).
const FLAP_SETTINGS: &[FlapSetting] = &[
    flap("-12", Some(180.), 270.),
    flap("-10", Some(160.), 270.),
    flap("-8", Some(145.), 270.),
    flap("-4", Some(100.), 270.),
    flap("0", Some(80.), 270.),
    flap("+4", None, 190.),
    flap("+6", None, 190.),
    flap("+8", None, 190.),
    flap("L1", None, 150.),
    flap("L2", None, 150.),
];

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

/// Diagram 3, for the wing loading of 36.5 kg/m². The DFVLR measured this polar. The points
/// are on the lowest sink rate of all flap settings.
const POLAR_15M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.64)),
        (kmh(130.), mps(1.01)),
        (kmh(170.), mps(1.79)),
    ],
    kg(36.5 * AREA_15M),
);

/// Diagram 17/2, for the wing loading of 36 kg/m². The manufacturer calculated this polar.
const POLAR_17M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.58)),
        (kmh(130.), mps(0.93)),
        (kmh(170.), mps(1.73)),
    ],
    kg(36. * AREA_17M),
);

const SPAN_15M: PresetConfiguration = PresetConfiguration {
    id: "15m",
    name: Some("15 m"),
    weglide_id: Some(48),
    // DMSt, page 3
    dmst_index: Some(107.),
    // OLC
    olc_handicap: Some(107.),
    ..base(POLAR_15M, AREA_15M)
};

const SPAN_17M: PresetConfiguration = PresetConfiguration {
    id: "17m",
    name: Some("17 m"),
    weglide_id: Some(124),
    // DMSt, page 2
    dmst_index: Some(109.),
    // OLC
    olc_handicap: Some(109.),
    ..base(POLAR_17M, AREA_17M)
};

/// Adds the values of the DG-200 and the DG-200/17, which have wings of glass fiber.
const fn glass_wing(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        // Page 9
        water_tanks: Some(const { &[wing_tank(2. * 65., 130)] }),
        // Maintenance manual, diagram 17/3, which is the placard of the DG-200/17. The
        // DG-200 has the same wing without the removable tips.
        max_airbrake_speed: Some(kmh(270.)),
        ..configuration
    }
}

/// Adds the values of the DG-200/17C, which has wings of carbon fiber.
///
/// The airbrake limit is empty, because no available source gives it for this wing. The wings
/// have the same span and the same area as the wings of the DG-200/17. The polar, the stall
/// speed, and the flap speeds are therefore also valid for the DG-200/17C.
const fn carbon_wing(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        // Brochure, page 2, and type overview, page 1
        water_tanks: Some(const { &[wing_tank(160., 160)] }),
        ..configuration
    }
}

/// - Dump time: the capacity divided by the rate of 1 L/s from page 21. The Hungarian
///   manual, page 25, gives this rate for open valves, so it is the rate of both tanks.
///   The DG-202 has new valves (brochure, page 1), but no source gives their rate.
/// - Arm: no available source gives it.
const fn wing_tank(capacity: f64, dump_time: u64) -> WaterTank {
    WaterTank {
        name: "Wing",
        capacity: liters(capacity),
        dump_time: Some(seconds(dump_time)),
        arm: None,
    }
}

/// The loading of all variants.
const LOADING: Preset = Preset {
    // Maintenance manual, page 2, which gives 560 to 580 mm without a sign. The limits of the
    // empty aircraft in diagram 17/1 agree with about 560 mm for the aft limit, and
    // with about 580 mm for the forward limit.
    seats: Some(Seats::One {
        arm: Some(mm(-560.)),
    }),
    // Maintenance manual, page 2
    baggage_arm: Some(mm(180.)),
    // An optional holder at the instrument console takes a weight of 2.2 kg, which
    // replaces 3.6 kg of pilot mass (page 9). The manuals give no maximum mass and no arm.
    trim_ballast: None,
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "DG-200",
    presets: &[
        Preset {
            id: "dg-200",
            name: "DG-200",
            alternative_names: &["DG-202"],
            typical_empty_mass: Some(kg(238.)),
            configurations: &[PresetConfiguration {
                id: "default",
                name: None,
                ..glass_wing(SPAN_15M)
            }],
            ..LOADING
        },
        Preset {
            id: "dg-200-17",
            name: "DG-200/17",
            alternative_names: &["DG-200", "DG-202", "DG-202/17"],
            typical_empty_mass: Some(kg(238.)),
            configurations: &[glass_wing(SPAN_15M), glass_wing(SPAN_17M)],
            ..LOADING
        },
        Preset {
            id: "dg-200-17c",
            name: "DG-200/17C",
            alternative_names: &["DG-200", "DG-202", "DG-202/17C"],
            typical_empty_mass: Some(kg(238.)),
            configurations: &[
                PresetConfiguration {
                    // EASA.A.239, page 33
                    max_takeoff_mass: Some(kg(480.)),
                    ..carbon_wing(SPAN_15M)
                },
                carbon_wing(SPAN_17M),
            ],
            ..LOADING
        },
    ],
};
