use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, FlapSetting, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "2B manual": Flight Manual SZD-42-2, issue II, November 1978, Polish edition.
//   BG-110/2 names this issue. The available copy is a transcription without page
//   numbers, so the comments count its pages from the title page. LBA 341 names an
//   edition of December 1985, which was not available.
// - "2B maintenance manual": Technical Description, Technical Service Manual SZD-42-2,
//   issue II, 1978, Russian edition with changes up to July 1979. LBA 341 names an
//   edition of June 1986, which was not available.
// - "BG-110/2": Polish type certificate data sheet BG-110/2, issue 3, March 2004.
//   EASA.A.319 refers to it for all limits.
// - "LBA 341": German type certificate data sheet 341 for the SZD-42-1, issue 1, and for
//   the SZD-42-2, issue 3, January 1991. The page numbers include the title page.
// - "Johnson report": R. H. Johnson, A Flight Test Evaluation of the Jantar 1 and 2A,
//   Soaring, April 1977. The page numbers are the ones of the copy on ssa.org.
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// No manual of the SZD-42-1 was available. The other sources do not give its stall
// speed, approach speed, dump time, or load arms.

/// The values that both variants share.
///
/// The 2B manual and BG-110/2 give no altitude for the constant V<sub>NE</sub>.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        // DMSt, page 1
        dmst_index: Some(113.),
        // OLC
        olc_handicap: Some(113.),
        // BG-110/2, page 2
        wing_area: Some(m2(14.25)),
        // BG-110/2, page 3, and 2B manual, page 2. LBA 341, page 3, gives 240 km/h for the
        // SZD-42-2.
        vne: Some(Vne {
            speed: kmh(250.),
            constant_up_to: None,
            table: &[],
        }),
        max_aerotow_speed: Some(kmh(140.)),
        max_airbrake_speed: Some(kmh(250.)),
        ..PresetConfiguration::with_polar(polar)
    }
}

const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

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

const SZD_42_1: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(434),
    // BG-110/2, page 3, which gives equivalent airspeeds. No source gives indicated
    // airspeeds for this variant. LBA 341, page 3, gives a maximum mass of 598 kg, but it
    // covers only one aircraft (page 4).
    max_takeoff_mass: Some(kg(605.)),
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(135.),
        dump_time: None,
        arm: None,
    }]),
    vra: Some(kmh(165.)),
    va: Some(kmh(165.)),
    max_landing_gear_speed: Some(kmh(180.)),
    // BG-110/2, page 4, does not permit winch launches.
    max_winch_launch_speed: None,
    // BG-110/2, page 3, and LBA 341, page 3. The limit for the positive settings is
    // 140 km/h in rough air. No source gives the switch speeds.
    flaps: Some(Flaps::Settings {
        reference_mass: None,
        settings: &[
            flap("-2", None, 250.),
            flap("-1", None, 250.),
            flap("0", None, 250.),
            flap("+1", None, 165.),
            flap("+2", None, 165.),
        ],
    }),
    // BG-110/2, page 3
    center_of_gravity_limits: center_of_gravity_limits(243., 407.5),
    // Johnson report, page 2, figure 3, which gives a best glide ratio of 45. The 2B manual
    // gives 50.3, but the wing of the SZD-42-2 has another position and another angle on
    // the fuselage (BG-110/2, page 2).
    ..base(Polar::from_points(
        [
            (kmh(90.), mps(0.55)),
            (kmh(130.), mps(1.01)),
            (kmh(170.), mps(1.99)),
        ],
        lb(945.),
    ))
};

const SZD_42_2: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(435),
    // 2B manual, page 3
    max_takeoff_mass: Some(kg(649.)),
    // 2B manual, page 15 (capacity) and page 13 (dump time)
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(167.),
        dump_time: Some(seconds(7 * 60)),
        arm: None,
    }]),
    // 2B manual, page 10, for the flap setting +2. It is 80 km/h for 649 kg.
    stall_speed: Some(StallSpeed {
        speed: kmh(63.),
        mass: Some(kg(432.)),
    }),
    // 2B manual, page 13, which gives 90 to 100 km/h without water
    min_approach_speed: Some(kmh(90.)),
    // 2B manual, page 2. LBA 341, page 3, gives 185 km/h for the VRA, 240 km/h for the
    // landing gear, and 200 km/h for the positive flap settings.
    vra: Some(kmh(200.)),
    va: Some(kmh(185.)),
    max_winch_launch_speed: Some(kmh(115.)),
    max_landing_gear_speed: Some(kmh(250.)),
    // 2B manual, page 17 (switch speeds) and page 2 (maximum speeds)
    flaps: Some(Flaps::Settings {
        reference_mass: Some(kg(458.)),
        settings: &[
            flap("-2", Some(160.), 250.),
            flap("-1", Some(120.), 250.),
            flap("0", Some(95.), 250.),
            flap("+1", Some(80.), 225.),
            flap("+2", None, 225.),
        ],
    }),
    // BG-110/2, page 3. The 2B manual, page 3, gives the same limits as 23 to 42.5 % of the
    // mean aerodynamic chord.
    center_of_gravity_limits: center_of_gravity_limits(235.7, 378.2),
    // 2B manual, page 17. The curve on page 26 agrees with this table.
    ..base(Polar::from_points(
        [
            (kmh(90.), mps(0.50)),
            (kmh(130.), mps(0.94)),
            (kmh(180.), mps(2.20)),
        ],
        kg(458.),
    ))
};

pub(crate) const FAMILY: Family = Family {
    name: "Jantar 2",
    presets: &[
        // This preset has the limits of the SZD-42-1 and also covers the SZD-42, which
        // has a wing of two parts. The SZD-42 has a maximum mass of 580 kg, 130 kg
        // of water, a VA of 160 km/h, and a VRA of 160 km/h without water and 155 km/h with
        // water. Its other limits are the same (BG-110/2, pages 2 and 3).
        Preset {
            id: "jantar-2",
            name: "Jantar 2",
            alternative_names: &[
                "SZD-42 Jantar 2",
                "SZD-42-1 Jantar 2",
                "SZD-42-1 Jantar 2A",
                "SZD-42",
                "SZD-42-1",
                "Jantar 2A",
            ],
            seats: Some(Seats::One { arm: None }),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(356.)),
            configurations: &[SZD_42_1],
            ..Preset::EMPTY
        },
        // The winch hook is an option (BG-110/2, page 2).
        Preset {
            id: "jantar-2b",
            name: "Jantar 2B",
            alternative_names: &["SZD-42-2 Jantar 2B", "SZD-42-2 Jantar 2", "SZD-42-2"],
            // 2B maintenance manual, page 36, for a pilot of 110 kg with the back rest in
            // position 5. The arm is -745 mm in position 3. For a pilot of 55 kg, it is -745 to
            // -710 mm in positions 1 to 3.
            seats: Some(Seats::One {
                arm: Some(mm(-684.)),
            }),
            // The same page, which gives a tolerance of ±100 mm
            baggage_arm: Some(mm(850.)),
            // 2B maintenance manual, page 17 (mass) and page 36 (arm), for two plates at the
            // base of the instrument panel
            trim_ballast: Some(TrimBallast {
                name: "Cockpit",
                max_mass: kg(8.),
                piece_mass: Some(kg(4.)),
                arm: Some(mm(-1250.)),
            }),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(356.)),
            configurations: &[SZD_42_2],
            ..Preset::EMPTY
        },
    ],
};
