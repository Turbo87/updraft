use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Equipment, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
};

// Sources:
//
// - "Manual": Flight Manual ASK 23 B, February 1986, with the amendments up to technical
//   note 8, November 1990. The presets use pages 9, 13, 14, 25, and 31 for both variants,
//   because they are unchanged pages of the ASK 23 manual of February 1985.
// - "French manual": Manuel de vol ASK 23 B, edition 1, June 1993
// - "Maintenance manual": Maintenance Manual ASK 23, February 1985, with the amendments up
//   to technical note 12, June 1997
// - "TN 3": Technical note 3 of Alexander Schleicher for the ASK 23, February 1986. It
//   describes the conversion to the B.
// - "Brochure": ASK 23, Alexander Schleicher, no date and no page numbers
// - "Web page": ASK 23 / ASK 23 B, Alexander Schleicher, retrieved on 2026-12-13
// - "LBA 353": German type certificate data sheet 353, issue 4, March 1992. The ASK 23 and
//   the ASK 23 B have separate sheets. The page numbers count from the title page and are
//   valid for both.
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The datum of all sources is the leading edge of the wing at the root rib.

/// The values that both variants share.
///
/// The B has larger airbrakes and a lower maximum mass (TN 3, page 1). The landing gear is
/// fixed, so it has no maximum speed.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    // Maintenance manual, page 7, and manual, page 7
    wing_area: Some(m2(12.9)),
    // DMSt, page 5
    dmst_index: Some(92.),
    // LBA 353, page 2, describes no water tanks and no flaps.
    water_tanks: Some(&[]),
    flaps: Some(Flaps::None),
    // Manual, page 31, from the diagram. Page 25 gives 64.5 km/h for the maximum mass, but
    // the diagram gives 63 km/h for 380 kg.
    stall_speed: Some(StallSpeed {
        speed: kmh(60.),
        mass: Some(kg(340.)),
    }),
    // Manual, page 25
    min_approach_speed: Some(kmh(80.)),
    // Manual, page 9. The calculated speeds above 3000 m agree with the table on this page.
    vne: Some(Vne {
        speed: kmh(215.),
        constant_up_to: Some(meters(3000.)),
        table: &[],
    }),
    vra: Some(kmh(145.)),
    va: Some(kmh(145.)),
    max_winch_launch_speed: Some(kmh(125.)),
    max_aerotow_speed: Some(kmh(145.)),
    // The airbrakes have no limit below the VNE. The French manual, page 1.1, says this for
    // the B. For the smaller airbrakes of the ASK 23, only the brochure gives a speed. It is
    // 220 km/h, the same as the VNE in the brochure, but the certified VNE is 215 km/h.
    max_airbrake_speed: Some(kmh(215.)),
    // LBA 353, page 3, and manual, page 11
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(285.),
        aft: mm(455.),
    })),
    // French manual, page 5.2, the curve that the DFVLR and the Idaflieg measured in August
    // 1984. The web page shows the same curve for the ASK 23. The manual, page 29, has
    // another curve for 340 kg with a higher sink rate at high speeds, for example 2.9 m/s
    // instead of 2.35 m/s at 160 km/h.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.75)),
            (kmh(130.), mps(1.45)),
            (kmh(170.), mps(2.7)),
        ],
        kg(346.),
    ))
};

/// The loading of both variants. The French manual, page 6.2, gives the same arms for the B.
const LOADING: Preset = Preset {
    // Maintenance manual, page 24, for a pilot of 70 kg. The arm is -570 mm for 110 kg. The
    // aft limit in the diagram on page 28 agrees with the arm for 70 kg. Two statements in
    // the manual do not agree with it: the arm moves aft by 4.6 mm for each additional 10 kg
    // (page 24), and the example on page 29 uses -570 mm for 70 kg.
    seats: Some(Seats::One {
        arm: Some(mm(-455.)),
    }),
    // Maintenance manual, page 24
    baggage_arm: Some(mm(170.)),
    // Maintenance manual, page 24, for a bottle of 4 L. The mass is the one of the oxygen
    // system in the example on page 27.
    removable_equipment: &[Equipment {
        name: "Oxygen bottle",
        mass: kg(5.5),
        arm: Some(mm(170.)),
    }],
    // Manual, pages 13 and 14, and maintenance manual, page 24. The weights are behind the
    // rudder pedals.
    trim_ballast: Some(TrimBallast {
        name: "Nose",
        max_mass: kg(10.),
        piece_mass: Some(kg(1.)),
        arm: Some(mm(-1160.)),
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "ASK 23",
    presets: &[
        Preset {
            id: "ask-23",
            name: "ASK 23",
            typical_empty_mass: Some(kg(240.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(175),
                // OLC
                olc_handicap: Some(92.),
                // LBA 353, page 3, and maintenance manual, page 8
                max_takeoff_mass: Some(kg(380.)),
                ..BASE
            }],
            ..LOADING
        },
        Preset {
            id: "ask-23-b",
            name: "ASK 23 B",
            typical_empty_mass: Some(kg(240.)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(176),
                // The OLC list has no entry for the B.
                olc_handicap: None,
                // Manual, page 11
                max_takeoff_mass: Some(kg(360.)),
                ..BASE
            }],
            ..LOADING
        },
    ],
};
