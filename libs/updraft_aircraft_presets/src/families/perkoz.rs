use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
};

// Sources:
//
// - "Manual": Flight Manual SZD-54-2, document 542.4.01, issue II, April 2014,
//   revision 2, May 2017, English edition with imperial units
// - "Metric manual": the same manual with revision 1, July 2015, English edition with
//   metric units. The presets use it for values that revision 2 does not change.
// - "Maintenance manual": Technical Service Manual SZD-54-2, document 542.4.02, issue
//   II, April 2014, revision 2, May 2017, English edition with imperial units
// - "EASA.A.574": Type certificate data sheet EASA.A.574, issue 03, July 2017
// - "BE-002": Service Bulletin BE-002/54-2/2017 A, June 2018
// - "Brochure": SZD-54-2 Perkoz, Allstar PZL Glider, 2025, English edition
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// The datum of all arms is the leading edge of the wing at the root rib.
//
// The preset has the limits of the utility category. The aerobatic category is
// approved only for the flat tips (Manual, page 2.5). Its limits are 590 kg, 269 km/h
// for V<sub>NE</sub>, and 194 km/h for V<sub>RA</sub> and V<sub>A</sub> (EASA.A.574,
// pages 4 and 5).
//
// Serial numbers up to 542.A.17.017W have stricter limits without BE-002: 585 kg, 160
// km/h for V<sub>RA</sub> and V<sub>A</sub>, 150 km/h for the aerotow, 140 km/h for the
// winch launch, and a forward center of gravity limit of 273 mm. Their limits in the
// aerobatic category are 565 kg, 266 km/h for V<sub>NE</sub>, and 190 km/h for
// V<sub>RA</sub> and V<sub>A</sub> (Metric manual, pages 2.2 and 2.4).

/// The values that all wing tips share.
const fn base(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // EASA.A.574, page 5, and Manual, page 2.4
        max_takeoff_mass: Some(kg(615.)),
        // EASA.A.574, page 4, describes no water tanks and no flaps.
        water_tanks: Some(&[]),
        flaps: Some(Flaps::None),
        // Manual, page 2.3, for the maximum mass. Page 4.15 gives about 54 kt without a
        // mass.
        min_approach_speed: Some(kt(57.)),
        // EASA.A.574, page 4. The Manual, page 2.2, gives the same speeds in knots. The
        // landing gear is fixed, so it has no maximum speed.
        vra: Some(kmh(166.)),
        va: Some(kmh(166.)),
        max_winch_launch_speed: Some(kmh(144.)),
        max_aerotow_speed: Some(kmh(164.)),
        // EASA.A.574, page 4, and Metric manual, page 2.2. The calculation repeats the
        // table in kilometers and the table in knots (Manual, page 2.2).
        vne: Some(Vne {
            speed: kmh(244.),
            constant_up_to: Some(meters(3000.)),
            table: &[],
        }),
        // EASA.A.574, page 4, as the speed for the load factors with extended airbrakes
        max_airbrake_speed: Some(kmh(244.)),
        // EASA.A.574, page 5. The Manual, page 2.4, gives the same limits in inches.
        center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
            forward: mm(258.),
            aft: mm(495.),
        })),
        ..PresetConfiguration::with_polar(polar)
    }
}

/// The values that the flat tips and the winglets share.
const fn span_17_5m(polar: Polar) -> PresetConfiguration {
    PresetConfiguration {
        // The DMSt list, the OLC list, and WeGlide do not distinguish the winglets.
        weglide_id: Some(286),
        // DMSt, page 8
        dmst_index: Some(98.),
        // OLC
        olc_handicap: Some(98.),
        // EASA.A.574, page 4
        wing_area: Some(m2(16.36)),
        // Manual, page 5.5, which gives one value for both tips. It is 37 kt for 487 kg.
        stall_speed: Some(StallSpeed {
            speed: kt(43.),
            mass: Some(kg(615.)),
        }),
        ..base(polar)
    }
}

// The polars are the curves for the higher mass. The Manual has the same diagrams in
// imperial units on the same pages. The Brochure, page 2, has almost the same curves
// for the winglets and for 20 m.
//
// The diagrams also have curves for 442 kg. The preset does not use them, because they
// do not agree with the other curves: their best glide ratios are 7 to 10 % lower, but
// the mass has almost no effect on this ratio. The Brochure gives glide ratios of 38
// and 42, which are higher than in all of its curves.

/// Metric manual, page 5.6
const POLAR_FLAT_TIPS: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.91)),
        (kmh(130.), mps(1.28)),
        (kmh(170.), mps(2.71)),
    ],
    kg(565.),
);

/// Metric manual, page 5.7
const POLAR_WINGLETS: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.83)),
        (kmh(130.), mps(1.23)),
        (kmh(170.), mps(2.7)),
    ],
    kg(585.),
);

/// Metric manual, page 5.8
const POLAR_20M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.71)),
        (kmh(130.), mps(1.22)),
        (kmh(170.), mps(2.75)),
    ],
    kg(585.),
);

pub(crate) const FAMILY: Family = Family {
    name: "Perkoz",
    presets: &[Preset {
        id: "szd-54-2-perkoz",
        name: "SZD-54-2 Perkoz",
        alternative_names: &["Perkoz", "SZD-54 Perkoz", "SZD-54-2", "SZD-54"],
        // Metric manual, page 6.4. The front arm is the result of the formula for a pilot
        // of 85 kg. It is -1180 mm up to 70 kg and -1210 mm from 95 kg. The formula in the
        // Manual mixes inches and millimeters. The rear arm is the value for the rearmost
        // position of the seat. It is -110, -135, and -160 mm for the other positions.
        seats: Some(Seats::Tandem {
            front_arm: Some(mm(-(1180. + 1.2 * (85. - 70.)))),
            rear_arm: Some(mm(-85.)),
        }),
        // Metric manual, page 6.4
        baggage_arm: Some(mm(800.)),
        // The fin can have a battery or fixed ballast. The empty mass includes both of them
        // (Maintenance manual, pages 7.3 and 7.6), so they are not in the list.
        removable_equipment: &[],
        // Metric manual, page 6.4. The two weights are on the floor in front of the front
        // seat (Maintenance manual, page 1.5).
        trim_ballast: Some(TrimBallast {
            name: "Nose",
            max_mass: kg(12.),
            piece_mass: Some(kg(6.)),
            arm: Some(mm(-1682.)),
        }),
        // EASA.A.574, page 4, describes no engine.
        engine: Some(Engine::None),
        typical_empty_mass: Some(kg(375.)),
        configurations: &[
            PresetConfiguration {
                id: "17-5m",
                name: Some("17.5 m"),
                ..span_17_5m(POLAR_FLAT_TIPS)
            },
            PresetConfiguration {
                id: "17-5m-winglets",
                name: Some("17.5 m winglets"),
                ..span_17_5m(POLAR_WINGLETS)
            },
            // These tips always have winglets.
            PresetConfiguration {
                id: "20m",
                name: Some("20 m"),
                weglide_id: Some(365),
                // DMSt, page 8
                dmst_index: Some(102.),
                // OLC
                olc_handicap: Some(102.),
                // EASA.A.574, page 4
                wing_area: Some(m2(17.3)),
                // Manual, page 5.5
                stall_speed: Some(StallSpeed {
                    speed: kt(42.),
                    mass: Some(kg(615.)),
                }),
                ..base(POLAR_20M)
            },
        ],
        ..Preset::EMPTY
    }],
};
