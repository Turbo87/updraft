use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne,
};

// Sources:
//
// - "EASA.SAS.A.028": Specific Airworthiness Specification EASA.SAS.A.028, issue 02,
//   February 2022, which replaces the German type certificate 213
// - "G28EU": FAA type certificate data sheet G28EU, revision 5, March 2012
// - "DFVLR 1972": Laurson and Zacher, Flugmessungen mit 25 Segelflugzeugen, DFVLR,
//   extended version of a lecture at the OSTIV Congress of 1972, in OSTIV Publication
//   XII. The pages are the pages of the article.
// - "DFVLR 1977": Laurson and Zacher, Flugmessungen an 35 Segelflugzeugen und
//   Motorseglern, DFVLR, reprint from aerokurier 1977 in OSTIV Publication XIII. The
//   pages are the pages of the article.
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-16, which has no page numbers
//
// The flight manual (December 1972, with later changes) was not available. For this
// reason, the approach speed and the decrease of V<sub>NE</sub> with altitude are
// missing.
//
// The datum of all arms is the leading edge of the wing, 500 mm from the center line
// (EASA.SAS.A.028, page 5, and G28EU, page 1).
//
// The preset has the limits of the normal category. In the aerobatic category, the
// maximum mass is only 280 kg, and V<sub>NE</sub> is 280 km/h (EASA.SAS.A.028, pages 4
// and 5). This category requires TM 101-1 and TM 101-3 (page 6).
//
// These variants are missing:
//
// - The wing extension to 15 m (EASA.SAS.A.028, page 6) has no known polar.
// - The winglets of TM 101-31 (EASA.SAS.A.028, page 6) are not in the DMSt list, the
//   OLC list, and WeGlide.
// - The prototype V1 is a single aircraft with a V<sub>NE</sub> of 220 km/h and a
//   maximum mass of 280 kg (LBA data sheet I 3 - 213/75, May 1977).

const SPAN_13_6M: PresetConfiguration = PresetConfiguration {
    id: "13-6m",
    name: Some("13.6 m"),
    weglide_id: Some(186),
    // EASA.SAS.A.028, page 3
    wing_area: Some(m2(8.58)),
    // DMSt, page 5
    dmst_index: Some(88.),
    // OLC
    olc_handicap: Some(88.),
    // EASA.SAS.A.028, page 5
    max_takeoff_mass: Some(kg(310.)),
    // EASA.SAS.A.028, page 3, describes no water tanks. The trailing edge flaps on the
    // same page are the airbrakes. The landing gear is fixed.
    water_tanks: Some(&[]),
    flaps: Some(Flaps::None),
    // DFVLR 1972, page 8, as the indicated airspeed of the prototype, without a mass.
    // G28EU, page 4, gives a speed only for extended airbrakes.
    stall_speed: Some(StallSpeed {
        speed: kmh(68.),
        mass: None,
    }),
    // G28EU, page 2, which gives 81 kt as the start of the yellow arc. EASA.SAS.A.028
    // does not give this speed.
    vra: Some(kmh(150.)),
    // EASA.SAS.A.028, page 4, for all serial numbers. G28EU, page 1, gives 81 kt (150
    // km/h), but says that EASA.SAS.A.028 replaces it.
    va: Some(kmh(170.)),
    max_winch_launch_speed: Some(kmh(130.)),
    max_aerotow_speed: Some(kmh(150.)),
    // EASA.SAS.A.028, page 4, which does not give an altitude
    vne: Some(Vne {
        speed: kmh(250.),
        constant_up_to: None,
        table: &[],
    }),
    // G28EU, page 1, which gives 135 kt for the airbrakes and for V<sub>NE</sub>
    max_airbrake_speed: Some(kmh(250.)),
    // EASA.SAS.A.028, page 5
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(235.),
        aft: mm(335.),
    })),
    // DFVLR 1972, page 6, with the wing area from page 2. The first sink rate comes from
    // the best glide ratio. The measured aircraft is the prototype, which has the same
    // external shape as the series (page 4).
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(93.), mps(93. / 3.6 / 33.5)),
            (kmh(120.), mps(1.21)),
            (kmh(150.), mps(2.)),
        ],
        kg(31.6 * 8.55),
    ))
};

/// The wing extension of TM 101-14.
///
/// EASA.SAS.A.028, page 6, permits it and gives no separate limits, so the preset uses
/// the limits of the 13.6 m wing. TM 101-14 was not available.
const SPAN_15_5M: PresetConfiguration = PresetConfiguration {
    id: "15-5m",
    name: Some("15.5 m"),
    weglide_id: Some(157),
    // DFVLR 1977, page 4
    wing_area: Some(m2(9.17)),
    // DMSt, page 5
    dmst_index: Some(96.),
    // OLC
    olc_handicap: Some(96.),
    // DFVLR 1977, page 6, as the indicated airspeed, without a mass
    stall_speed: Some(StallSpeed {
        speed: kmh(69.),
        mass: None,
    }),
    // DFVLR 1977, page 5. The first sink rate comes from the best glide ratio.
    polar: Polar::from_points(
        [
            (kmh(90.), mps(90. / 3.6 / 37.)),
            (kmh(120.), mps(1.1)),
            (kmh(180.), mps(2.88)),
        ],
        kg(32.2 * 9.17),
    ),
    ..SPAN_13_6M
};

pub(crate) const FAMILY: Family = Family {
    name: "Salto",
    presets: &[Preset {
        id: "salto",
        name: "Salto",
        alternative_names: &["H 101", "H 101 Salto", "Salto H 101", "H 101 15"],
        // G28EU, page 1, for the most aft position. The sheet prints +9.58 in, which is
        // behind the axle of the main wheel (6.4 in). The pilot sits in front of the axle
        // (DFVLR 1972, page 5, drawing), so the preset uses a negative arm.
        seats: Some(Seats::One {
            arm: Some(mm(-9.58 * 25.4)),
        }),
        engine: Some(Engine::None),
        configurations: &[SPAN_13_6M, SPAN_15_5M],
        ..Preset::EMPTY
    }],
};
