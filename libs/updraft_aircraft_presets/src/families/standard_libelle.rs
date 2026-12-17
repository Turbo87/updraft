use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "German manual": Flight and Service Manual Standard Libelle 201 B, July 1972,
//   German edition. Page 9 was not available.
// - "English manual": the English translation of the same edition. Page E10
//   was not available.
// - "TN": technical notes of Glasflügel and Glasfaser-Flugzeug-Service for the
//   Standard Libelle
// - "Glasfaser-Flugzeug-Service": the page about the Standard Libelle on the website
//   of Glasfaser-Flugzeug-Service, which supports the type, retrieved 2026-12-13
// - "EASA.A.241": Type certificate data sheet EASA.A.241, issue 06, October 2025
// - "G12EU": FAA type certificate data sheet G12EU for the Standard Libelle and the
//   Standard Libelle 201 B, revision 5, September 1975
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// The preset has the values of the Standard Libelle 201 B, which is standard from
// serial number 322 (TN 201-11). The original Standard Libelle has a VNE of 220 km/h,
// a maximum mass of 290 kg (EASA.A.241, page 30), and no water. TN 201-10 permits the
// conversion of an original to the 201 B with water, and TN 201-11 without water. The
// DMSt list, the OLC list, and WeGlide do not distinguish the two variants.
//
// Some variants and configurations are missing, because no source gives a polar:
//
// - The 201 B with 17 m (EASA.A.241, page 35)
// - The Standard Libelle 203, which has a T-tail. The certificate is limited to two
//   aircraft (EASA.A.241, pages 37 and 38).
// - The Standard Libelle 204. TN 203-3 names only one aircraft.

const STANDARD_TIPS: PresetConfiguration = PresetConfiguration {
    id: "default",
    name: Some("Standard tips"),
    weglide_id: Some(151),
    // Glasfaser-Flugzeug-Service
    wing_area: Some(m2(9.8)),
    // DMSt, page 5
    dmst_index: Some(98.),
    // OLC
    olc_handicap: Some(98.),
    // German manual, page 4, and EASA.A.241, page 34. The English manual, page E4,
    // gives 315 kg as the limit without water, also for aircraft without water bags. The
    // other sources do not have this limit, and TN 201-11 permits 350 kg without water
    // bags.
    max_takeoff_mass: Some(kg(350.)),
    // German manual, page 10. The water bags are an option. The manuals give no dump
    // time and no arm.
    water_tanks: Some(
        const {
            &[WaterTank {
                name: "Wing",
                capacity: liters(2. * 25.),
                dump_time: None,
                arm: None,
            }]
        },
    ),
    // English manual, page E9
    stall_speed: Some(StallSpeed {
        speed: kt(38.),
        mass: Some(lb(695.)),
    }),
    // German manual, page 10. The speed is 95 km/h with water.
    min_approach_speed: Some(kmh(85.)),
    // EASA.A.241, page 34. For VA, page E11 of the English manual gives 81 kt, which is
    // the same speed.
    vra: Some(kmh(150.)),
    va: Some(kmh(150.)),
    // German manual, page 11
    max_winch_launch_speed: Some(kmh(120.)),
    max_aerotow_speed: Some(kmh(150.)),
    // German manual, page 11. The manuals do not say how VNE decreases with altitude.
    vne: Some(Vne {
        speed: kmh(250.),
        constant_up_to: None,
        table: &[],
    }),
    // G12EU, page 2, which gives 135 kt for the airbrakes and for VNE
    max_airbrake_speed: Some(kmh(250.)),
    // EASA.A.241, page 33. Landing flaps are possible as a later modification (page
    // 35).
    flaps: Some(Flaps::None),
    // German manual, page 6, and EASA.A.241, page 34
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(244.),
        aft: mm(348.),
    })),
    // The manuals contain no polar, and no available source gives another one.
    ..PresetConfiguration::with_polar(Polar::from_coefficients((2.14, -3., 1.7), kg(294.)))
};

/// The removable winglets of TN 201-30 and TN 201-42.
///
/// TN 201-30 changes only the rigging instructions in the manual, so the limits are
/// the same as with the standard tips. TN 201-42 changes the same page, and
/// EASA.A.241, page 35, permits both types of winglets without other limits. No
/// source gives a polar, a wing area, or a stall speed with winglets, so these values
/// are the ones of the standard tips.
const WINGLETS: PresetConfiguration = PresetConfiguration {
    id: "winglets",
    name: Some("Winglets"),
    weglide_id: Some(493),
    // DMSt, page 5
    dmst_index: Some(99.),
    // OLC
    olc_handicap: Some(99.),
    ..STANDARD_TIPS
};

pub(crate) const FAMILY: Family = Family {
    name: "Standard Libelle",
    presets: &[Preset {
        id: "standard-libelle",
        name: "Standard Libelle",
        alternative_names: &[
            "Standard Libelle 201 B",
            "Std. Libelle",
            "Std. Libelle 201 B",
            "Libelle Std.",
            "Libelle 201 B",
            "H 201 B",
        ],
        // G12EU, page 2. The English manual, page E6, gives only a range from -11.8 in
        // to -15.75 in, which depends on the position of the seat.
        seats: Some(Seats::One {
            arm: Some(mm(-14. * 25.4)),
        }),
        engine: Some(Engine::None),
        typical_empty_mass: Some(kg(185.)),
        configurations: &[STANDARD_TIPS, WINGLETS],
        ..Preset::EMPTY
    }],
};
