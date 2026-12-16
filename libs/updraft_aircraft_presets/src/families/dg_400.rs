use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "DG-400 manual": Flight Manual DG-400, September 1982, revision 18, January
//   2001. A later revision of the German manual (June 2004, technical note 826/45)
//   changes only the page about engine problems.
// - "French manual": Manuel de vol DG 400, edition 1, with the pages of technical
//   note 826/24, August 1991
// - "Maintenance manual of the DG-200": Maintenance Manual DG-200, January 1978, with page
//   2 of November 1979
// - "EASA.A.239": Type certificate data sheet EASA.A.239, issue 11, November 2025
// - "G52EU": FAA type certificate data sheet G52EU, revision 3, February 2023
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// A page number without the name of a document is valid for the DG-400 manual.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The maintenance manual of the DG-400 was not available. The flight manuals do not give the
// arms of the water, the fuel, the baggage, and the battery. The arms of the first
// three come from G52EU, page 2.
//
// The DG-400 has no configuration with winglets, because the wing is not strong
// enough for them (leaflet of DG Flugzeugbau, Japanese edition, file of April 2003).

/// The area of the wing in m², which converts the wing loadings to masses.
/// Page 4, and EASA.A.239, page 60.
const AREA_15M: f64 = 10.;
const AREA_17M: f64 = 10.57;

/// The arm of the wing water and the fuel in mm. G52EU, page 2.
///
/// The sheet gives "11 in. (230 mm)", but 11 in are 279 mm. The value in mm is probably the
/// original one. The sheet also gives 560 mm for the pilot and 180 mm for the baggage, and
/// the maintenance manual of the DG-200, page 2, has 560 to 580 mm and 180 mm.
const WATER_AND_FUEL_ARM: f64 = 230.;

/// The values that both spans share.
const fn base(polar: Polar, wing_area: f64) -> PresetConfiguration {
    PresetConfiguration {
        wing_area: Some(m2(wing_area)),
        // Page 20 (capacity), and French manual, page 4.11 (rate of 0.6 L/s for each
        // tank). The pilot opens both tanks together (page 42). The tanks are an
        // option.
        water_tanks: Some(
            const {
                &[WaterTank {
                    name: "Wing",
                    capacity: liters(2. * 45.),
                    dump_time: Some(seconds(75)),
                    arm: Some(mm(WATER_AND_FUEL_ARM)),
                }]
            },
        ),
        // Page 37, for the wing loading of 38 kg/m² and flap setting L1
        stall_speed: Some(StallSpeed {
            speed: kmh(67.),
            mass: Some(kg(38. * wing_area)),
        }),
        // Page 16
        min_approach_speed: Some(kmh(100.)),
        // Page 18. The table gives slightly lower speeds than a constant true airspeed.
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
            // Page 52, for the wing loading of 40 kg/m²
            reference_mass: Some(kg(40. * wing_area)),
            settings: FLAP_SETTINGS,
        }),
        // Page 20. The diagram in the French manual, page 2.3, has a narrower range
        // above 400 kg. Its aft limit is 363 mm at 480 kg.
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(250.),
            aft: mm(390.),
        })),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// Pages 18 and 38 (maximum speeds), French manual, page 2.1 (maximum speed of
/// setting +6), and page 52 (switch speeds).
///
/// The manual gives no lower end for setting +8 and no range for the settings +4,
/// +6, and L1. Setting +4 is for weak thermals, and +6 is for climbs with the
/// engine (page 51).
const FLAP_SETTINGS: &[FlapSetting] = &[
    flap("-10", Some(170.), 270.),
    flap("-8", Some(155.), 270.),
    flap("-4", Some(105.), 270.),
    flap("0", Some(85.), 270.),
    flap("+4", None, 190.),
    flap("+6", None, 190.),
    flap("+8", None, 190.),
    flap("L1", None, 150.),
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

/// Page 53, for the wing loading of 36.5 kg/m².
const POLAR_15M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.61)),
        (kmh(130.), mps(1.)),
        (kmh(170.), mps(1.78)),
    ],
    kg(36.5 * AREA_15M),
);

/// Page 54, for the wing loading of 36 kg/m².
const POLAR_17M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.56)),
        (kmh(130.), mps(0.92)),
        (kmh(170.), mps(1.74)),
    ],
    kg(36. * AREA_17M),
);

pub(crate) const FAMILY: Family = Family {
    name: "DG-400",
    presets: &[Preset {
        id: "dg-400",
        name: "DG-400",
        // French manual, page 1.7. G52EU, page 2, gives -560 mm.
        seats: Some(Seats::One {
            arm: Some(mm(-526.)),
        }),
        // G52EU, page 2
        baggage_arm: Some(mm(180.)),
        // Page 60. This battery replaces the engine batteries for the flight without
        // the engine. That flight also needs a tail weight of 1.5 kg.
        removable_equipment: &[Equipment {
            name: "Baggage battery",
            mass: kg(2.7),
            arm: None,
        }],
        // The nose weights are only for aircraft that were delivered to France
        // (technical note 826/7, July 1984). The French manual gives 2.5 kg and two
        // times 1.8 kg (page 2.4) with an arm of -1725 mm (page 1.7).
        trim_ballast: None,
        // Page 4
        engine: Some(Engine::SelfLaunch(Drive::Petrol)),
        // The fuselage tank. Two wing tanks with 15 L each are an option. They have the
        // same arm.
        fuel: Some(Fuel {
            // Page 6: usable fuel
            capacity: Some(liters(20.)),
            // Page 44. The consumption is 18 to 19 L/h in cruise flight (page 38).
            consumption_per_hour: Some(liters(20.)),
            arm: Some(mm(WATER_AND_FUEL_ARM)),
        }),
        typical_empty_mass: Some(kg(310.)),
        configurations: &[
            PresetConfiguration {
                id: "15m",
                name: Some("15 m"),
                weglide_id: Some(49),
                // DMSt, page 3
                dmst_index: Some(107.),
                // OLC
                olc_handicap: Some(107.),
                // Page 19
                max_takeoff_mass: Some(kg(480.)),
                ..base(POLAR_15M, AREA_15M)
            },
            PresetConfiguration {
                id: "17m",
                name: Some("17 m"),
                weglide_id: Some(125),
                // DMSt, page 2
                dmst_index: Some(109.),
                // OLC
                olc_handicap: Some(109.),
                // Page 19
                max_takeoff_mass: Some(kg(460.)),
                ..base(POLAR_17M, AREA_17M)
            },
        ],
        ..Preset::EMPTY
    }],
};
