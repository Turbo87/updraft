use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "Manual": Manuel de vol PIK 30, edition 1, October 1985, with revision 1 of
//   December 1986
// - "DGAC 170": DGAC data sheet 170 for the PIK 20 E II F and the PIK 30, edition 3,
//   October 1985
//
// A page number without the name of a document is valid for the manual.
//
// All arms have the same datum: 2113 mm in front of the first wing fitting tube.
//
// The PIK-30 also has tips for 17 m. They are missing here, because no source gives a polar.
// The manual gives only the minimum sink rate and the best glide ratio for 460 kg (page
// 5/1), but the stall speeds for this mass fit an aircraft of about 350 kg.
//
// The DMSt list (DAeC Indexliste DMSt 2027, page 2) and WeGlide have the PIK-30 in the 18 m
// class, so their index of 107 is for 17 m. The OLC list of 2026-12-14 has 107 for "PIK 30"
// and 111 for "Issoire, PIK-30M", without a span. The configuration with 15 m therefore has
// no index, no handicap, and no WeGlide ID.

const CONFIGURATION_15M: PresetConfiguration = PresetConfiguration {
    id: "15m",
    name: Some("15 m"),
    // Page 1/2
    wing_area: Some(m2(10.)),
    // Page 2/6
    max_takeoff_mass: Some(kg(470.)),
    // Page 1/4 (capacity) and page 1/6 (arm). The tanks are an option. The manual gives no
    // dump time.
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(2. * 40.),
        dump_time: None,
        arm: Some(mm(2270.)),
    }]),
    // Page 5/1, for the flap setting +16°
    stall_speed: Some(StallSpeed {
        speed: kmh(67.),
        mass: Some(kg(360.)),
    }),
    // Page 2/3, for the maximum takeoff mass. Page 4/17 gives 95 km/h at 370 kg.
    min_approach_speed: Some(kmh(105.)),
    // Page 2/2. The manual does not decrease VNE with altitude.
    vne: Some(Vne {
        speed: kmh(260.),
        constant_up_to: None,
        table: &[],
    }),
    vra: Some(kmh(215.)),
    va: Some(kmh(190.)),
    max_winch_launch_speed: Some(kmh(125.)),
    max_aerotow_speed: Some(kmh(190.)),
    // DGAC 170, section 1.2
    max_airbrake_speed: Some(kmh(260.)),
    // Page 5/7 (switch speeds) and page 2/2 (maximum speeds). The diagram starts at 70 km/h,
    // so it does not show the lower end of the range for +12°.
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(360.)),
        settings: &[
            flap("-12", Some(185.), 260.),
            flap("-8", Some(165.), 260.),
            flap("-4", Some(110.), 260.),
            flap("0", Some(90.), 260.),
            flap("+4", Some(80.), 215.),
            flap("+8", Some(74.), 215.),
            flap("+12", None, 215.),
            flap("+16", None, 155.),
        ],
    }),
    // Page 2/6
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(2267.),
        aft: mm(2443.),
    })),
    // Page 5/1: minimum sink rate, best glide ratio of 39.5, and the curve at 170 km/h. The
    // table and the curve are the ones of the PIK-20E. The printed curve has a best glide
    // ratio of 41. The quadratic curve is within 0.03 m/s of it from 80 to 180 km/h.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(77.), mps(0.61)),
            (kmh(103.), mps(103. / 3.6 / 39.5)),
            (kmh(170.), mps(1.88)),
        ],
        kg(360.),
    ))
};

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

pub(crate) const FAMILY: Family = Family {
    name: "PIK-30",
    presets: &[Preset {
        id: "pik-30",
        name: "PIK-30",
        // Page 4/20, for a pilot of average height. The arm is 1420 mm for a short pilot and
        // 1500 mm for a tall pilot (page 1/6).
        seats: Some(Seats::One {
            arm: Some(mm(1450.)),
        }),
        // Page 1/6
        baggage_arm: Some(mm(2200.)),
        // Page 2/7 (mass) and page 1/6 (arm)
        trim_ballast: Some(TrimBallast {
            name: "Nose",
            max_mass: kg(7.),
            piece_mass: Some(kg(7.)),
            arm: Some(mm(255.)),
        }),
        // Page 2/4
        engine: Some(Engine::SelfLaunch(Drive::Petrol)),
        fuel: Some(Fuel {
            // Page 2/4: usable fuel
            capacity: Some(liters(28.)),
            // Page 5/2, for the climb. It is 17.2 L/h in cruise flight.
            consumption_per_hour: Some(liters(22.4)),
            // Page 1/6
            arm: Some(mm(1900.)),
        }),
        configurations: &[CONFIGURATION_15M],
        ..Preset::EMPTY
    }],
};
