use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "EASA.A.092": Type certificate data sheet EASA.A.092, issue 05, November 2026
// - "Brochure": Antares 18T, Lange Aviation, German edition, September 2016
// - "Technical data": Antares 18S/T, technical data page of the Lange Aviation
//   website, 2010
// - "Polar diagram": Antares 18S/T, calculated polars, on the technical data page
// - "Aerodynamics": Antares 18S/T, aerodynamics page of the Lange Aviation website,
//   2010
// - "Flight report": segelfliegen magazin, 2006, report about the Antares 18S,
//   reprinted by Lange Flugzeugbau
// - "Engine article": "The engine purrs: Antares 18T now ready for registration",
//   news page of the Lange Aviation website, retrieved on 2026-12-15
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// No manual was available. The sources do not give the loading arms, the dump time,
// the switch speeds of the flaps, the maximum airbrake speed, and a decrease of the
// VNE with altitude. The approach speed is empty, because only the flight report
// (page 5) gives it: 90 km/h for the prototype of the 18S.
//
// EASA.A.092 does not cover the Antares 18S. Its speed limits and the limits of its
// center of gravity are not in the preset.
//
// The Antares 18P with a pulse jet has no preset. The DMSt list, the OLC list, and
// WeGlide do not contain it.

/// The values that both variants share, because they have the same wing.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        // Technical data, and brochure, page 2. EASA.A.092, page 10, gives 11.9 m², but
        // the aspect ratio of 29.54 in the other two sources agrees only with 10.97 m².
        wing_area: Some(m2(10.97)),
        // DMSt, page 2
        dmst_index: Some(120.),
        // OLC
        olc_handicap: Some(119.),
        // Technical data, and EASA.A.092, page 11 (18T). The brochure, page 2, gives
        // 660 kg for the 18T.
        max_takeoff_mass: Some(kg(600.)),
        // Technical data, and brochure, page 2. The wing holds 208 L and the fin holds
        // 6 L (aerodynamics). The pilot can dump the outer tanks before the inner tanks,
        // and the fin dumps a matching share with each stage. The preset has one tank,
        // because no source gives the arms.
        water_tanks: Some(
            const {
                &[WaterTank {
                    name: "Wing",
                    capacity: liters(214.),
                    dump_time: None,
                    arm: None,
                }]
            },
        ),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// Flight report, page 3 (settings of the 18S). The 18T has the same wing. The maximum
/// speed is for the settings +1 and +2.
const fn flap_settings(max_speed: Option<f64>) -> [FlapSetting; 6] {
    [
        flap("-3", None),
        flap("-2", None),
        flap("-1", None),
        flap("0", None),
        flap("+1", max_speed),
        flap("+2", max_speed),
    ]
}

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

const SEATS: Option<Seats> = Some(Seats::One { arm: None });

pub(crate) const FAMILY: Family = Family {
    name: "Antares 18",
    presets: &[
        Preset {
            id: "antares-18s",
            name: "Antares 18S",
            seats: SEATS,
            // Technical data
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(280.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(75),
                // Technical data, without the flap setting
                stall_speed: Some(StallSpeed {
                    speed: kmh(61.),
                    mass: Some(kg(350.)),
                }),
                flaps: Some(Flaps::Settings {
                    reference_mass: None,
                    settings: &flap_settings(None),
                }),
                // Polar diagram
                ..base(Polar::from_points(
                    [
                        (kmh(90.), mps(0.49)),
                        (kmh(130.), mps(0.79)),
                        (kmh(170.), mps(1.56)),
                    ],
                    kg(350.),
                ))
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "antares-18t",
            name: "Antares 18T",
            seats: SEATS,
            // EASA.A.092, page 10
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // EASA.A.092, page 11: total minus unusable fuel
                capacity: Some(liters(16.5 - 0.2)),
                // Engine article: a full tank is sufficient for about one hour at full
                // power.
                consumption_per_hour: Some(liters(16.5 - 0.2)),
                arm: None,
            }),
            typical_empty_mass: Some(kg(325.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(76),
                // Technical data, without the flap setting. The brochure, page 2, gives
                // 66 km/h for 405 kg.
                stall_speed: Some(StallSpeed {
                    speed: kmh(65.),
                    mass: Some(kg(395.)),
                }),
                // EASA.A.092, page 11
                vra: Some(kmh(195.)),
                va: Some(kmh(195.)),
                vne: Some(Vne {
                    speed: kmh(280.),
                    constant_up_to: None,
                    table: &[],
                }),
                max_winch_launch_speed: Some(kmh(160.)),
                max_aerotow_speed: Some(kmh(185.)),
                max_landing_gear_speed: Some(kmh(195.)),
                // EASA.A.092, page 11 (maximum speed)
                flaps: Some(Flaps::Settings {
                    reference_mass: None,
                    settings: &flap_settings(Some(210.)),
                }),
                // EASA.A.092, page 11
                center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                    CenterOfGravityRange {
                        forward: mm(290.),
                        aft: mm(408.),
                    },
                )),
                // Polar diagram. The brochure, page 3, has almost the same curve, but for
                // 405 kg. The curve of the 18S agrees better with 395 kg.
                ..base(Polar::from_points(
                    [
                        (kmh(90.), mps(0.5)),
                        (kmh(130.), mps(0.75)),
                        (kmh(170.), mps(1.4)),
                    ],
                    kg(395.),
                ))
            }],
            ..Preset::EMPTY
        },
    ],
};
