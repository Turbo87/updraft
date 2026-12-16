use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne,
};

// Sources:
//
// - "Manual": Flight Manual SZD-51-1, issue II, May 2016, English edition
// - "1984 manual": Flight Manual SZD-51-1, issue I, December 1984, English edition
// - "EASA.A.309": Type certificate data sheet EASA.A.309, issue 02, September 2016
// - "Brochure": SZD-51-1 Junior, Allstar PZL Glider, 2025, English edition
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The datum of all arms is the leading edge of the wing at the root rib.
//
// All serial numbers have the same limits (EASA.A.309, pages 4 and 6).

pub(crate) const FAMILY: Family = Family {
    name: "Junior",
    presets: &[Preset {
        id: "szd-51-1-junior",
        name: "SZD-51-1 Junior",
        alternative_names: &[
            "SZD-51 Junior",
            "SZD Junior",
            "SZD-51-1",
            "SZD-51",
            "Junior",
        ],
        // Manual, page 6.4, for a pilot from 80 to 110 kg. The arm is -500 mm for a
        // pilot from 55 to 80 kg. The manual prints the arms without a sign, and figure
        // 6/3 on page 6.5 shows the pilot in front of the datum.
        seats: Some(Seats::One {
            arm: Some(mm(-510.)),
        }),
        // Manual, page 6.4, for the lower compartment behind the back rest. The upper
        // compartment is only for permanently installed equipment (page 7.15).
        baggage_arm: Some(mm(120.)),
        // Manual, page 6.6, describes only a permanent balancing weight. In the 1984
        // manual, pages 54 and 55, a pilot below 57 kg needs a balancing mass in the
        // instrument panel. No available source gives its arm.
        trim_ballast: None,
        // EASA.A.309, page 3
        engine: Some(Engine::None),
        typical_empty_mass: Some(kg(242.)),
        configurations: &[PresetConfiguration {
            id: "default",
            weglide_id: Some(181),
            // Manual, page 1.4
            wing_area: Some(m2(12.51)),
            // DMSt, page 5
            dmst_index: Some(90.),
            // OLC
            olc_handicap: Some(90.),
            // Manual, page 2.4
            max_takeoff_mass: Some(kg(380.)),
            // Brochure, page 1
            water_tanks: Some(&[]),
            flaps: Some(Flaps::None),
            // Manual, page 5.3, for the forward center of gravity. It is 55 km/h for the
            // aft center of gravity. The manual gives no mass.
            stall_speed: Some(StallSpeed {
                speed: kmh(68.),
                mass: None,
            }),
            // Manual, page 2.3
            min_approach_speed: Some(kmh(90.)),
            // Manual, page 2.2. The landing gear is fixed (page 1.3), so it has no
            // maximum speed.
            vra: Some(kmh(155.)),
            va: Some(kmh(155.)),
            max_winch_launch_speed: Some(kmh(130.)),
            max_aerotow_speed: Some(kmh(150.)),
            // Manual, page 2.2. The calculation repeats the table up to 6000 m.
            vne: Some(Vne {
                speed: kmh(220.),
                constant_up_to: Some(meters(2000.)),
                table: &[],
            }),
            // Manual, page 4.11, which permits the airbrakes at all permitted airspeeds
            max_airbrake_speed: Some(kmh(220.)),
            // Manual, page 2.4
            center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                CenterOfGravityRange {
                    forward: mm(287.),
                    aft: mm(482.),
                },
            )),
            // Manual, page 5.5
            ..PresetConfiguration::with_polar(Polar::from_points(
                [
                    (kmh(80.), mps(0.63)),
                    (kmh(130.), mps(1.60)),
                    (kmh(170.), mps(3.12)),
                ],
                kg(333.),
            ))
        }],
        ..Preset::EMPTY
    }],
};
