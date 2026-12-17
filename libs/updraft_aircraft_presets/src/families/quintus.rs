use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, Vne, WaterTank,
};

// Sources:
//
// - "EASA.A.063": Type certificate data sheet EASA.A.063, issue 06, February 2026
// - "Brochure": Quintus M, Schempp-Hirth, January 2012
// - "Announcement": Quintus M, Schempp-Hirth, April 2011, one page about the Quintus M and
//   the Antares 23E
// - "Nordic Gliding": test of the Quintus M, Nordic Gliding, April 2017
// - "Engine web page": product page of the engine Solo 2625 02i KR48, Binder Motorenbau,
//   retrieved on 2026-12-16
// - "Idaflieg list": list of measured aircraft, web page of Idaflieg, retrieved on
//   2026-12-16
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-16, which has no page numbers
//
// The flight manual and the maintenance manual of October 2024 were not available. The
// sources do not give the stall speed, the approach speed, the maximum airbrake speed, the
// switch speeds of the flaps, the dump time, and the arms.
//
// The certificate also names a water tank in the fin (page 52). It is missing, because no
// source gives its capacity or says if the pilot can dump it in flight.

const fn flap(name: &'static str, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: Some(kmh(max_speed)),
    }
}

/// The polar of the Antares 23E and 23T, which comes from the previous built-in list. **It is
/// only an approximation.** This is an exception to the rule that variants with the same polar
/// have the same wing geometry. Idaflieg measured the Quintus M in 2019, but sells the report
/// only on request (Idaflieg list).
///
/// - Both types have a span of 23 m. The wing areas are 14.70 m² and 14.75 m².
/// - Both types have inner wings from Lange Aviation. The Quintus M has outer wings,
///   winglets, and a fuselage from Schempp-Hirth (Announcement and Nordic Gliding).
/// - The polar has a best glide ratio of 60. Nordic Gliding estimates the same value for the
///   Quintus M.
const POLAR: Polar = Polar::from_coefficients((0.74, -1.26, 1.), kg(560.));

pub(crate) const FAMILY: Family = Family {
    name: "Quintus",
    presets: &[Preset {
        id: "quintus-m",
        name: "Quintus M",
        alternative_names: &["Quintus"],
        // Brochure, page 2
        typical_empty_mass: Some(kg(500.)),
        seats: Some(Seats::One { arm: None }),
        // EASA.A.063, page 52
        engine: Some(Engine::SelfLaunch(Drive::Petrol)),
        fuel: Some(Fuel {
            // EASA.A.063, page 53: fuselage tank minus unusable fuel. A wing tank with 12.5 L
            // of usable fuel is an option. The brochure, page 2, gives a maximum of 40 L, but
            // is older than the certificate.
            capacity: Some(liters(9.3 - 1.)),
            // Engine web page
            consumption_per_hour: Some(liters(24.5)),
            arm: None,
        }),
        configurations: &[PresetConfiguration {
            id: "default",
            weglide_id: Some(394),
            // EASA.A.063, page 52
            wing_area: Some(m2(14.7)),
            // DMSt, page 1
            dmst_index: Some(126.),
            // OLC
            olc_handicap: Some(124.),
            // EASA.A.063, page 53
            max_takeoff_mass: Some(kg(850.)),
            // Brochure, page 2. Nordic Gliding says that the 250 L are in the wings, with
            // five tanks in each wing. It also says that the control system empties the inner
            // tanks first when the pilot dumps only a part of the water.
            water_tanks: Some(&[WaterTank {
                name: "Wing",
                capacity: liters(250.),
                dump_time: None,
                arm: None,
            }]),
            // EASA.A.063, page 53, for all speeds. The certificate gives no speed for a winch
            // launch, and the aircraft has only a nose tow hook. It does not say how VNE
            // decreases with altitude.
            vra: Some(kmh(180.)),
            va: Some(kmh(180.)),
            vne: Some(Vne {
                speed: kmh(270.),
                constant_up_to: None,
                table: &[],
            }),
            max_aerotow_speed: Some(kmh(180.)),
            max_landing_gear_speed: Some(kmh(180.)),
            flaps: Some(Flaps::Settings {
                reference_mass: None,
                settings: &[
                    flap("S", 270.),
                    flap("-3", 270.),
                    flap("-2", 270.),
                    flap("-1", 270.),
                    flap("0", 270.),
                    flap("+1", 180.),
                    flap("+2", 180.),
                    flap("L", 180.),
                ],
            }),
            // EASA.A.063, page 54
            center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                CenterOfGravityRange {
                    forward: mm(355.),
                    aft: mm(440.),
                },
            )),
            ..PresetConfiguration::with_polar(POLAR)
        }],
        ..Preset::EMPTY
    }],
};
