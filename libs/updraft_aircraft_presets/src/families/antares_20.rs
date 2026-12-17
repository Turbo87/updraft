use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Polar,
    Preset, PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "EASA.A.092": Type certificate data sheet EASA.A.092, issue 05, November 2026.
//   It calls the aircraft E1 Antares.
// - "Brochure": Antares 20E, Lange Aviation, German edition, March 2019
// - "Polar diagram": Antares 20E, calculated polars, on the technical data page of
//   the Lange Aviation website, 2006
// - "Flight report": segelfliegen 1/2004, pages 38 to 42, reprinted by Lange
//   Flugzeugbau
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-14, which has no page numbers
//
// No manual was available. The sources do not give the loading arms, the dump time,
// the switch speeds of the flaps, the maximum airbrake speed, and a decrease of the
// VNE with altitude. The approach speed is empty, because only the flight report
// (page 42) gives it: 115 km/h for the prototype.
//
// The wing with 21.5 m has no configuration, because no source gives its polar. It
// is an option of the Antares 20E with a maximum takeoff mass of 602 kg (EASA.A.092,
// page 6), and the standard wing of the Antares 21E.
//
// The Antares with an FES has no preset, because no document with its data was
// available. The DMSt list and WeGlide call it AT01.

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

pub(crate) const FAMILY: Family = Family {
    name: "Antares 20",
    presets: &[Preset {
        id: "antares-20e",
        name: "Antares 20E",
        alternative_names: &["E1 Antares", "Antares E1"],
        seats: Some(Seats::One { arm: None }),
        // EASA.A.092, page 5
        engine: Some(Engine::SelfLaunch(Drive::Electric)),
        typical_empty_mass: Some(kg(460.)),
        configurations: &[PresetConfiguration {
            id: "default",
            weglide_id: Some(411),
            // EASA.A.092, page 5. The brochure, page 2, gives 12.6 m².
            wing_area: Some(m2(12.52)),
            // DMSt, page 1
            dmst_index: Some(122.),
            // OLC, as "Antares 20m"
            olc_handicap: Some(121.),
            // EASA.A.092, page 6
            max_takeoff_mass: Some(kg(660.)),
            // Brochure, page 2. Each wing has two tanks (flight report, page 39).
            water_tanks: Some(&[WaterTank {
                name: "Wing",
                capacity: liters(100.),
                dump_time: None,
                arm: None,
            }]),
            // Brochure, page 2, without the flap setting
            stall_speed: Some(StallSpeed {
                speed: kmh(73.),
                mass: Some(kg(545.)),
            }),
            // EASA.A.092, page 6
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
            // Flight report, page 40 (settings, with +2 for the landing), and
            // EASA.A.092, page 6 (maximum speeds)
            flaps: Some(Flaps::Settings {
                reference_mass: None,
                settings: &[
                    flap("-3", None),
                    flap("-2", None),
                    flap("-1", None),
                    flap("0", None),
                    flap("+1", Some(210.)),
                    flap("+2", Some(210.)),
                ],
            }),
            // EASA.A.092, page 6
            center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                CenterOfGravityRange {
                    forward: mm(290.),
                    aft: mm(398.),
                },
            )),
            // Polar diagram. The brochure, page 3, has the same curve, but for 545 kg.
            ..PresetConfiguration::with_polar(Polar::from_points(
                [
                    (kmh(90.), mps(0.5)),
                    (kmh(130.), mps(0.66)),
                    (kmh(170.), mps(1.16)),
                ],
                kg(530.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
