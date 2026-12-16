use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "EASA.A.063": Type certificate data sheet EASA.A.063, issue 06, February 2026
// - "LBA 868 4T": Type certificate data sheet LBA 868, part Nimbus-4T, issue 1, June
//   1993. The page numbers include the title page.
// - "Nimbus 4 brochure": Nimbus-4, Schempp-Hirth, June 2007
// - "4M brochure": Nimbus-4M, Schempp-Hirth, September 2000
// - "4DM brochure": Nimbus-4 D/DT/DM, Schempp-Hirth, June 2007. The page numbers
//   include the title page.
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// No manual of the three variants was available. The sources do not give the
// arms, the switch speeds of the flaps, the approach speed, and the maximum
// airbrake speed.
//
// The two-seat variants are in the Nimbus 4D family. They have another wing. The
// Quintus M is on the same certificate, but it has a span of 23 m.

/// The flap limits of all variants. EASA.A.063, page 42 for the Nimbus 4, page 17
/// for the 4T, and page 10 for the 4M.
const FLAPS: &[FlapSetting] = &[
    flap("-2", 275.),
    flap("-1", 275.),
    flap("0", 180.),
    flap("+1", 160.),
    flap("+2", 160.),
    flap("L", 160.),
];

const fn flap(name: &'static str, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: Some(kmh(max_speed)),
    }
}

const fn center_of_gravity_limits(forward: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(450.),
    }))
}

/// The values that all variants share.
///
/// The polar is the one of the 4M. All variants have the same wing, so they use the
/// same polar. The Nimbus 4 brochure, page 3, gives a best glide ratio of more than
/// 60 and a minimum sink rate of about 0.38 m/s.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    // EASA.A.063, page 41 for the Nimbus 4, page 16 for the 4T, and page 7 for the
    // 4M. The Nimbus 4 brochure, page 3, gives 17.86 m².
    wing_area: Some(m2(17.8)),
    // DMSt, page 1
    dmst_index: Some(124.),
    // OLC
    olc_handicap: Some(124.),
    // Nimbus 4 brochure, page 2, which gives about 300 L for "full water tanks". All
    // variants also have a fin tank (EASA.A.063, pages 6, 15, and 40). No available
    // source gives its capacity or says if the 300 L include it.
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(300.),
        dump_time: None,
        arm: None,
    }]),
    // Nimbus 4 brochure, page 3, for the variant without an engine. It does not give
    // the mass or the flap setting.
    stall_speed: Some(StallSpeed {
        speed: kmh(66.),
        mass: None,
    }),
    // The same pages of EASA.A.063 as for the flaps. The certificate does not say how
    // the speed decreases with altitude.
    vra: Some(kmh(180.)),
    va: Some(kmh(180.)),
    vne: Some(Vne {
        speed: kmh(275.),
        constant_up_to: None,
        table: &[],
    }),
    max_winch_launch_speed: Some(kmh(150.)),
    max_aerotow_speed: Some(kmh(180.)),
    max_landing_gear_speed: Some(kmh(180.)),
    flaps: Some(Flaps::Settings {
        reference_mass: None,
        settings: FLAPS,
    }),
    ..PresetConfiguration::with_polar(Polar::from_coefficients((1.18, -1.75, 1.04), kg(605.)))
};

const SEATS: Option<Seats> = Some(Seats::One { arm: None });

pub(crate) const FAMILY: Family = Family {
    name: "Nimbus 4",
    presets: &[
        Preset {
            id: "nimbus-4",
            name: "Nimbus 4",
            seats: SEATS,
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(470.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(379),
                // EASA.A.063, page 42
                max_takeoff_mass: Some(kg(750.)),
                // EASA.A.063, page 43
                center_of_gravity_limits: center_of_gravity_limits(330.),
                ..BASE
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "nimbus-4t",
            name: "Nimbus 4T",
            seats: SEATS,
            // LBA 868 4T, page 2, and EASA.A.063, page 16
            engine: Some(Engine::Sustainer(Drive::Petrol)),
            fuel: Some(Fuel {
                // EASA.A.063, page 16: total minus unusable fuel. Serial numbers 18 and
                // 30 can have an additional tank of 11.25 L (pages 17 and 21).
                capacity: Some(liters(16. - 1.)),
                consumption_per_hour: None,
                arm: None,
            }),
            typical_empty_mass: Some(kg(520.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(381),
                // EASA.A.063, page 19. The limit is 850 kg with the optional technical
                // note 868-10 (page 21), but 800 kg for a winch launch.
                max_takeoff_mass: Some(kg(800.)),
                // EASA.A.063, page 19
                center_of_gravity_limits: center_of_gravity_limits(330.),
                ..BASE
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "nimbus-4m",
            name: "Nimbus 4M",
            seats: SEATS,
            // 4M brochure, page 1, and EASA.A.063, pages 7 and 8
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // EASA.A.063, page 8, for the SOLO engine of the aircraft since 2000 (4M
                // brochure, page 1): fuselage tank plus one wing tank minus unusable fuel.
                // A second wing tank of 15 L is an option. Aircraft with the Rotax engine
                // have two fuselage tanks with 25 L of usable fuel.
                capacity: Some(liters(10.9 + 15. - 1.4)),
                // 4DM brochure, page 5, in cruise flight. The 4DM has the same SOLO engine
                // with the same propeller (EASA.A.063, pages 8 and 25).
                consumption_per_hour: Some(liters(21.)),
                arm: None,
            }),
            typical_empty_mass: Some(kg(580.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(380),
                // EASA.A.063, page 11. The limit is 850 kg with the optional technical
                // note 868-10 (page 13), but 800 kg for a winch launch.
                max_takeoff_mass: Some(kg(800.)),
                // EASA.A.063, page 11
                center_of_gravity_limits: center_of_gravity_limits(355.),
                ..BASE
            }],
            ..Preset::EMPTY
        },
    ],
};
