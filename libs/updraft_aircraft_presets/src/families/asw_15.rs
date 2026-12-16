use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "LBA 272": German type certificate data sheet 272, issue 5, December 1997. The ASW
//   15 and the ASW 15 B have separate sheets with the same page numbers.
// - "G22EU": FAA type certificate data sheet G22EU, revision 2, February 2022
// - "B manual": Flight and Operations Manual ASW 15 B, May 1972, with revisions up to
//   March 1993, Czech translation
// - "TN 272-26": Technical note 272-26 of FBW-Flugzeugbau, November 1997, German
//   edition, with the changed pages of the two manuals. It describes the winglets.
// - "Brochure": ASW 15, Alexander Schleicher, without a date
// - "Web page": ASW 15 / 15 B, Alexander Schleicher, retrieved on 2026-12-13
// - "BGA sheet": BGA glider data sheet ASW 15A, August 2005. The British Gliding
//   Association (BGA) made it from the manual of 1970. The presets use it only for the
//   rough-air speed and the maneuvering speed of the ASW 15.
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The complete manual of the ASW 15 was not available.
//
// The datum is the leading edge of the wing at the root rib.
//
// An ASW 15 with the fuselage of the ASW 15 B keeps the manual and the limits of the
// ASW 15 (technical note 8 of Alexander Schleicher, September 1972).
//
// The ASW 15 M with an engine is not in the presets, because no certificate, manual, or
// polar was available.

/// The values that both variants share, with standard tips.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    name: Some("Standard tips"),
    // Web page
    wing_area: Some(m2(WING_AREA)),
    // DMSt, page 5
    dmst_index: Some(97.),
    // OLC. The list does not distinguish the ASW 15 and the ASW 15 B.
    olc_handicap: Some(97.),
    // LBA 272, page 3. It does not give an altitude for VNE.
    vne: Some(Vne {
        speed: kmh(220.),
        constant_up_to: None,
        table: &[],
    }),
    // G22EU, pages 1 and 2, which give 119 kt for the airbrakes and for VNE
    max_airbrake_speed: Some(kmh(220.)),
    flaps: Some(Flaps::None),
    // Web page, curve for the wing loading of 27.7 kg/m², which ends at 156 km/h. The web
    // page gives one wing geometry for both variants. The best glide ratio of the curve is
    // 35, but the table on the web page gives 36.5. The curves in the brochures of the two
    // variants are more optimistic, with a best glide ratio of 38.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.71)),
            (kmh(120.), mps(1.18)),
            (kmh(150.), mps(1.98)),
        ],
        kg(27.7 * WING_AREA),
    ))
};

/// The wing area in m², which converts the wing loading to a mass.
const WING_AREA: f64 = 11.;

const ASW_15: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(135),
    // Brochure, page 2, for a wing loading of 28 kg/m²
    stall_speed: Some(StallSpeed {
        speed: kmh(63.),
        mass: Some(kg(28. * WING_AREA)),
    }),
    // BGA sheet. The brochure and G22EU give the VNE for rough air. The preset uses the
    // lower speed.
    vra: Some(kmh(150.)),
    va: Some(kmh(150.)),
    // LBA 272, page 3
    max_takeoff_mass: Some(kg(318.)),
    max_winch_launch_speed: Some(kmh(110.)),
    max_aerotow_speed: Some(kmh(150.)),
    center_of_gravity_limits: center_of_gravity_limits(220., 380.),
    // Web page
    water_tanks: Some(&[]),
    ..BASE
};

const ASW_15_B: PresetConfiguration = PresetConfiguration {
    weglide_id: Some(513),
    // B manual, page 12. The manual also gives 70 km/h for 408 kg.
    stall_speed: Some(StallSpeed {
        speed: kmh(64.),
        mass: Some(kg(300.)),
    }),
    // B manual, page 13
    min_approach_speed: Some(kmh(90.)),
    // B manual, page 5. G22EU, page 2, gives 350 kg for aircraft without water tanks, which
    // are an option.
    max_takeoff_mass: Some(kg(408.)),
    // B manual, page 5: the start of the yellow arc. Page 4 and G22EU permit the VNE in
    // rough air.
    vra: Some(kmh(170.)),
    va: Some(kmh(170.)),
    max_winch_launch_speed: Some(kmh(120.)),
    max_aerotow_speed: Some(kmh(170.)),
    // B manual, page 6
    center_of_gravity_limits: center_of_gravity_limits(210., 380.),
    // B manual, page 18: the recommended amount and its dump time. The volume of the tanks
    // is 2 × 47.5 L, but some water escapes through the ventilation.
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(2. * 42.5),
        dump_time: Some(seconds(110)),
        arm: None,
    }]),
    ..BASE
};

const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

/// Adds the winglets to a configuration with standard tips.
///
/// LBA 272, page 4, permits the winglets on both variants. TN 272-26 does not change the
/// masses, the speed limits, or the center of gravity limits. It gives no polar or wing
/// area with winglets, so these values are the ones of the standard tips.
const fn winglets(
    configuration: PresetConfiguration,
    stall_speed: StallSpeed,
) -> PresetConfiguration {
    PresetConfiguration {
        id: "winglets",
        name: Some("Winglets"),
        weglide_id: Some(515),
        // DMSt, page 5
        dmst_index: Some(98.),
        // OLC
        olc_handicap: Some(98.),
        stall_speed: Some(stall_speed),
        ..configuration
    }
}

/// The loading of both variants.
const LOADING: Preset = Preset {
    // G22EU, pages 1 and 2
    seats: Some(Seats::One {
        arm: Some(mm(-23. * 25.4)),
    }),
    baggage_arm: Some(mm(6.5 * 25.4)),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "ASW 15",
    presets: &[
        Preset {
            id: "asw-15",
            name: "ASW 15",
            typical_empty_mass: Some(kg(230.)),
            configurations: &[
                ASW_15,
                winglets(
                    ASW_15,
                    // TN 272-26, page 11 of the ASW 15 manual: the speeds are 1 to 2 km/h
                    // lower.
                    StallSpeed {
                        speed: kmh(63. - 1.),
                        mass: Some(kg(28. * WING_AREA)),
                    },
                ),
            ],
            ..LOADING
        },
        Preset {
            id: "asw-15-b",
            name: "ASW 15 B",
            typical_empty_mass: Some(kg(230.)),
            configurations: &[
                ASW_15_B,
                winglets(
                    ASW_15_B,
                    // TN 272-26, page 12 of the B manual: the speeds are 1 to 2 km/h lower.
                    StallSpeed {
                        speed: kmh(64. - 1.),
                        mass: Some(kg(300.)),
                    },
                ),
            ],
            ..LOADING
        },
    ],
};
