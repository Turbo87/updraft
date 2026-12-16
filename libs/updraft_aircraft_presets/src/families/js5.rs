use crate::units::*;
use crate::{
    Drive, Engine, Family, FlapSetting, Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats,
    Vne, WaterTank,
};

// Sources:
//
// - "Brochure": JS5 Rey technical brochure, Jonker Sailplanes, version 9,
//   October 2025. The manufacturer calls its values general guidance.
// - "Vol à Voile": test of the JS5 prototype in Vol à Voile 233, November 2025,
//   published on the website of Jonker Sailplanes
// - "DMSt": DAeC Indexliste DMSt 2027
//
// No flight manual or maintenance manual was available, and the type certificate
// of the JS1 and the JS3 (EASA.A.616, issue 06, July 2023) does not cover the JS5.
// The sources do not give the stall speed, the limits for the winch launch, the
// landing gear, the airbrakes, and the flaps, the limits of the center of gravity,
// the loading arms, and the dump time. The approach speed is empty, because Vol à
// Voile, page 29, gives only the speeds that its pilot used. The OLC list of
// 2026-12-16 does not contain the JS5.
//
// These variants have no preset or configuration:
//
// - The JS5 without an engine. The brochure describes the engine as an option,
//   but on 2026-12-16, WeGlide, FlarmNet, and the DMSt list had no separate entry
//   for such an aircraft.
// - The span of 18 m. The manufacturer only announced these tips.

/// The values that both variants share.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    weglide_id: Some(655),
    // Brochure, page 3. The prototype had a limit of 770 kg (Vol à Voile, page 26).
    wing_area: Some(m2(13.2)),
    max_takeoff_mass: Some(kg(800.)),
    // DMSt, page 1
    dmst_index: Some(128.),
    // Brochure, page 4. It gives one value as the "Max Rough Air Speed VA".
    vra: Some(kmh(193.)),
    va: Some(kmh(193.)),
    max_aerotow_speed: Some(kmh(180.)),
    // The brochure does not say how the speed decreases with altitude.
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: None,
        table: &[],
    }),
    // Vol à Voile, pages 28 and 29. The test calls the last setting "landing", and the
    // JS1 and the JS3 call it "L".
    flaps: Some(Flaps::Settings {
        reference_mass: None,
        settings: &[
            flap("1"),
            flap("2"),
            flap("3"),
            flap("4"),
            flap("5"),
            flap("L"),
        ],
    }),
    // Brochure, page 4. All wing tanks are one tank, because the dump times and the
    // arms are not known.
    //
    // A tail tank of 9 L (Vol à Voile, page 28) is not in the list, because no source
    // says if the pilot can dump it in flight.
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(190.),
        dump_time: None,
        arm: None,
    }]),
    ..PresetConfiguration::with_polar(POLAR)
};

/// The sources give no speeds for the flaps.
const fn flap(name: &'static str) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: None,
    }
}

/// Brochure, page 3, which gives no mass. Vol à Voile, page 31, says that the
/// polar on the website of the manufacturer is for 800 kg. The website has the
/// same diagram. No source has a polar for the mass without water.
///
/// The points start at 110 km/h, because the sink rate in the diagram increases
/// quickly below 100 km/h. The calculated best glide ratio is 67, and the diagram
/// gives 68. The table on page 4 of the brochure gives 1.32 m/s at 200 km/h, but the
/// diagram shows 1.39 m/s.
const POLAR: Polar = Polar::from_points(
    [
        (kmh(110.), mps(0.47)),
        (kmh(150.), mps(0.69)),
        (kmh(190.), mps(1.22)),
    ],
    kg(800.),
);

const SEATS: Option<Seats> = Some(Seats::One { arm: None });

pub(crate) const FAMILY: Family = Family {
    name: "JS5",
    presets: &[
        Preset {
            id: "js5-sl",
            name: "JS5 SL",
            alternative_names: &["JS5", "JS5 Rey", "Jonker JS5"],
            seats: SEATS,
            // Brochure, page 6
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // The brochure gives three tanks of about 12 L each, and no unusable
                // fuel. The website gives 44 L for all types with this engine.
                capacity: Some(liters(3. * 12.)),
                consumption_per_hour: Some(liters(24.5)),
                arm: None,
            }),
            configurations: &[BASE],
            ..Preset::EMPTY
        },
        Preset {
            id: "js5-tj",
            name: "JS5 TJ",
            alternative_names: &["JS5", "JS5 Rey", "JS5 Jet", "Jonker JS5"],
            seats: SEATS,
            // Brochure, page 7
            engine: Some(Engine::Sustainer(Drive::Jet)),
            fuel: Some(Fuel {
                // The brochure gives 42 L, but the website of the manufacturer gives
                // this capacity for the JS1. The tanks of the JS5 prototype hold 34 L
                // (Vol à Voile, page 28).
                capacity: None,
                // The upper end of the range from 65 to 69 L/h at maximum thrust
                consumption_per_hour: Some(liters(69.)),
                arm: None,
            }),
            configurations: &[BASE],
            ..Preset::EMPTY
        },
    ],
};
