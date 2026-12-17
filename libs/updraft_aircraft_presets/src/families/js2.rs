use crate::units::*;
use crate::{
    Drive, Engine, Family, Fuel, Polar, Preset, PresetConfiguration, Seats, Vne, WaterTank,
};

// Sources:
//
// - "Brochure": JS2 Revenant Technical Brochure, Jonker Sailplanes, October 2025.
//   The page numbers count the cover as page 1.
// - "Web page": JS2 Revenant, Jonker Sailplanes, retrieved on 2026-12-16
// - "EASA.A.616": Type certificate data sheet EASA.A.616, issue 06, July 2023
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-16, which has no page numbers
//
// The manufacturer has not published the flight manual, and EASA.A.616 does not
// cover the JS2. The stall and approach speeds, the limits for the winch
// launch, the landing gear, and the airbrakes, the altitude for the constant V_NE, the
// flap settings, the center of gravity limits, the trim ballast, and all arms are
// therefore empty. The wing has the airfoil sections of the JS1 (brochure, page 4),
// but other wing areas, so the presets do not share its values.
//
// The web page calls its masses and performance data theoretical estimates.
//
// The brochure also offers the JS2 without an engine and with the jet (page 2). They
// have no preset. The DMSt list and WeGlide have only one JS2 for each span, and the
// OLC list has only the self-launching "JS 2 SL".

/// The values that both spans share.
const fn js2(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // Brochure, page 4. It gives one value as the "Max Rough Air Speed V_A".
        vra: Some(kmh(193.)),
        va: Some(kmh(193.)),
        max_aerotow_speed: Some(kmh(180.)),
        vne: Some(Vne {
            speed: kmh(270.),
            constant_up_to: None,
            table: &[],
        }),
        // Brochure, page 4. The total capacity is 186 L, but no source says where the
        // other 8 L are. The inner and outer panels have separate tanks that the pilot
        // can dump independently (web page), but no source gives their capacities.
        water_tanks: Some(
            const {
                &[WaterTank {
                    name: "Wing",
                    capacity: liters(178.),
                    dump_time: None,
                    arm: None,
                }]
            },
        ),
        ..PresetConfiguration::with_polar(polar)
    }
}

pub(crate) const FAMILY: Family = Family {
    name: "JS2",
    presets: &[Preset {
        id: "js2-sl",
        name: "JS2 SL",
        alternative_names: &["JS2", "JS2 Revenant", "Jonker JS2"],
        // Web page, for 21 m, without fuel
        typical_empty_mass: Some(kg(450.)),
        // Brochure, page 2
        seats: Some(Seats::One { arm: None }),
        // Brochure, page 6
        engine: Some(Engine::SelfLaunch(Drive::Petrol)),
        fuel: Some(Fuel {
            // The brochure does not give the unusable fuel.
            capacity: Some(liters(44.)),
            consumption_per_hour: Some(liters(24.5)),
            arm: None,
        }),
        configurations: &[
            PresetConfiguration {
                id: "18m",
                name: Some("18 m"),
                weglide_id: Some(619),
                // Brochure, page 3
                wing_area: Some(m2(11.21)),
                max_takeoff_mass: Some(kg(630.)),
                // DMSt, page 2. The OLC list has only the span of 21 m.
                dmst_index: Some(121.),
                // Web page. The brochure, page 3, has the same diagram in a lower
                // resolution. It has no curve for a lower wing loading. At 90 km/h,
                // the curve for 21 m is already in the steep part near the stall.
                ..js2(Polar::from_points(
                    [
                        (kmh(100.), mps(0.60)),
                        (kmh(140.), mps(0.73)),
                        (kmh(180.), mps(1.22)),
                    ],
                    kg(53. * 11.21),
                ))
            },
            PresetConfiguration {
                id: "21m",
                name: Some("21 m"),
                weglide_id: Some(618),
                // Brochure, page 3
                wing_area: Some(m2(12.39)),
                max_takeoff_mass: Some(kg(700.)),
                // DMSt, page 1
                dmst_index: Some(126.),
                // OLC
                olc_handicap: Some(126.),
                // Web page, as for 18 m. The rounded wing loading gives a mass slightly
                // above the maximum takeoff mass.
                ..js2(Polar::from_points(
                    [
                        (kmh(100.), mps(0.55)),
                        (kmh(140.), mps(0.66)),
                        (kmh(180.), mps(1.13)),
                    ],
                    kg(57. * 12.39),
                ))
            },
        ],
        ..Preset::EMPTY
    }],
};
