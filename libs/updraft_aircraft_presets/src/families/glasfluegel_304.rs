use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, FlapSetting, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "C manual": Flight Manual Glasflügel 304 C, December 2001, without revisions
// - "CZ manual" and "CZ-17 manual": Flight and Service Manual Glasflügel 304 CZ,
//   January 1998, and Glasflügel 304 CZ-17, March 2000. Only page 31 of both
//   manuals with change 1, December 2000, was available, from the bulletins
//   G304CZ-02 a) and G304CZ17-02 a) of HPH.
// - "CZ-17 brochure": Glasflügel 304 CZ-17, HPH, April 2005
// - "304 S brochure": HPH 304S 18 FAI-Class Glider, HPH, PDF file of November 2016
// - "Wasp web page": HPH 304C Wasp, HPH, retrieved 2026-12-13
// - "Johnson report": Richard H. Johnson, A Flight Test Evaluation of the HpH 304C
//   Wasp Standard Class Sailplane, December 2002
// - "Glasfaser-Flugzeug-Service": the page about the Glasflügel 304 on the website
//   of Glasfaser-Flugzeug-Service, which supports the type, retrieved 2026-12-13
// - "EASA.A.030": Type certificate data sheet EASA.A.030, issue 08, May 2025
// - "EASA.A.241": Type certificate data sheet EASA.A.241, issue 06, October 2025
// - "LBA 318 B" and "LBA 318 CZ": the LBA data sheets 318 for the Glasflügel 304 B,
//   issue 7, November 1990, and for the Glasflügel 304 CZ, issue 1, April 2000
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib, 425 mm
// from the center line.
//
// The manuals of the Glasflügel 304 and the 304 B were not available. The preset of
// the Glasflügel 304 also covers the 304 B, which has the same limits (LBA 318 B,
// pages 2 and 3). The DMSt list, the OLC list, and WeGlide do not distinguish them.
//
// The winglets are optional for all variants except the 304 B. There is no
// configuration for them, because the DMSt list and WeGlide do not have them, and the
// certificates give the same limits for both tips.
//
// The DMSt list, the OLC list, and WeGlide have a Glasflügel 304 with 17 m. It is
// missing here, because EASA.A.241 permits only 15 m.

/// The wing area for 15 m. Glasfaser-Flugzeug-Service, C manual, page 1-6, and
/// EASA.A.030, pages 5 and 9.
const WING_AREA: f64 = 9.88;

/// The polar for 15 m with flaps.
///
/// 304 S brochure, page 10. The diagram compares the 304 S with the 304 CZ at 353 kg,
/// which is the mass for a wing loading of 35.8 kg/m² with 15 m. It gives the glide
/// ratio, which is 40.6, 35.7, and 24.8 at these speeds.
///
/// The Glasflügel 304 also uses it. The drawings of the 304 CZ are the ones of the
/// 304 B with amendments (LBA 318 CZ, page 3), so the wing has the same geometry.
/// Glasfaser-Flugzeug-Service gives a best glide ratio of 42.7 at 310 kg for the
/// Glasflügel 304, and this polar has 41.4.
const POLAR_15M: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.62)),
        (kmh(130.), mps(1.01)),
        (kmh(170.), mps(1.9)),
    ],
    kg(353.),
);

/// The values that all variants and both spans share.
const BASE: PresetConfiguration = PresetConfiguration {
    // EASA.A.241, page 63, EASA.A.030, pages 6, 9, and 14, and C manual, page 2-3
    max_takeoff_mass: Some(kg(450.)),
    // EASA.A.241, page 62, EASA.A.030, pages 5, 9, and 13, and C manual, page 2-1
    max_winch_launch_speed: Some(kmh(150.)),
    max_aerotow_speed: Some(kmh(150.)),
    // C manual, page 4-9, and CZ manual, page 31. The CZ-17 manual, page 31, gives the
    // same capacity.
    //
    // No available source of the manufacturer gives the capacity of the Glasflügel
    // 304. The preset uses the tanks of the 304 CZ, because the drawings of the 304 CZ
    // are the ones of the 304 B with amendments (LBA 318 CZ, page 3).
    water_tanks: Some(
        const {
            &[WaterTank {
                name: "Wing",
                capacity: liters(115.),
                dump_time: Some(seconds(240)),
                arm: None,
            }]
        },
    ),
    ..PresetConfiguration::with_polar(POLAR_15M)
};

/// The stall speed of the variants with flaps for 15 m.
///
/// Glasfaser-Flugzeug-Service gives this speed for the Glasflügel 304, and the CZ-17
/// brochure, page 1, gives it for the 304 CZ-17. Both do not name the flap setting. The
/// brochure gives the wing area and the aspect ratio for 15 m, so the speed is not valid
/// for 17.4 m. The 304 CZ has the same wing as the 304 CZ-17 with 15 m.
const STALL_SPEED_15M: Option<StallSpeed> = Some(StallSpeed {
    speed: kmh(60.),
    mass: Some(kg(310.)),
});

/// V<sub>NE</sub> of the 304 C, the 304 CZ, and the 304 CZ-17.
///
/// EASA.A.030, pages 5, 9, and 13, and C manual, page 2-2. The certificate gives one
/// speed for each range of altitudes, for example 240 km/h from 4000 m to 5000 m. The
/// placard in the C manual, page 2-11, has fewer steps.
const VNE: Option<Vne> = Some(Vne {
    speed: kmh(250.),
    constant_up_to: Some(meters(4000.)),
    table: &[
        (meters(5000.), kmh(240.)),
        (meters(6000.), kmh(226.)),
        (meters(7000.), kmh(214.)),
        (meters(8000.), kmh(202.)),
        (meters(9000.), kmh(191.)),
        (meters(10000.), kmh(179.)),
        (meters(12000.), kmh(159.)),
    ],
});

/// The flap settings. The available sources give no recommended speed ranges.
const fn flaps(settings: &'static [FlapSetting; 5]) -> Option<Flaps> {
    Some(Flaps::Settings {
        reference_mass: None,
        settings,
    })
}

const fn flap(name: &'static str, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: Some(kmh(max_speed)),
    }
}

/// EASA.A.241, page 62, and EASA.A.030, page 5
const FLAPS: Option<Flaps> = flaps(&[
    flap("-2", 250.),
    flap("-1", 250.),
    flap("0", 250.),
    flap("+1", 200.),
    flap("+2", 200.),
]);

/// EASA.A.030, page 9
const FLAPS_CZ_17: Option<Flaps> = flaps(&[
    flap("-2", 250.),
    flap("-1", 250.),
    flap("0", 250.),
    flap("+1", 180.),
    flap("+2", 180.),
]);

const fn center_of_gravity_limits(aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(200.),
        aft: mm(aft),
    }))
}

/// The 304 CZ-17 with both spans. The lower limits are also valid for 15 m, because
/// EASA.A.030 gives one value for both spans.
const CZ_17: PresetConfiguration = PresetConfiguration {
    // EASA.A.030, page 9
    vra: Some(kmh(180.)),
    va: Some(kmh(180.)),
    vne: VNE,
    flaps: FLAPS_CZ_17,
    // EASA.A.030, page 10
    center_of_gravity_limits: center_of_gravity_limits(318.),
    ..BASE
};

/// The values that all presets share. EASA.A.241, pages 61 to 63, EASA.A.030, pages 5,
/// 6, 9, 10, 13, and 14. No available source gives an arm of the pilot.
const SAILPLANE: Preset = Preset {
    seats: Some(Seats::One { arm: None }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "Glasflügel 304",
    presets: &[
        Preset {
            id: "h-304",
            name: "Glasflügel 304",
            alternative_names: &[
                "Glasfluegel 304",
                "Glasflugel 304",
                "Glasflügel 304 B",
                "H 304",
            ],
            typical_empty_mass: Some(kg(235.)),
            configurations: &[PresetConfiguration {
                id: "default",
                weglide_id: Some(37),
                // DMSt, page 3
                dmst_index: Some(110.),
                // OLC
                olc_handicap: Some(110.),
                wing_area: Some(m2(WING_AREA)),
                stall_speed: STALL_SPEED_15M,
                // EASA.A.241, page 62. The certificate does not say how VNE decreases
                // with altitude.
                vra: Some(kmh(200.)),
                va: Some(kmh(200.)),
                vne: Some(Vne {
                    speed: kmh(250.),
                    constant_up_to: None,
                    table: &[],
                }),
                flaps: FLAPS,
                // EASA.A.241, page 63
                center_of_gravity_limits: center_of_gravity_limits(325.),
                ..BASE
            }],
            ..SAILPLANE
        },
        Preset {
            id: "hph-304-c",
            name: "HpH 304 C",
            alternative_names: &["HPH 304C Wasp", "Glasflügel 304 C", "304 C"],
            // C manual, page 2-5 (capacity) and page 2-11 (mass of one piece). The arm
            // is not in the manual. A box in the tail is an option (Wasp web page).
            trim_ballast: Some(TrimBallast {
                name: "Nose",
                max_mass: kg(6.),
                piece_mass: Some(kg(1.5)),
                arm: None,
            }),
            typical_empty_mass: Some(kg(235.)),
            configurations: &[PresetConfiguration {
                id: "default",
                weglide_id: Some(482),
                // DMSt, page 4
                dmst_index: Some(104.),
                // OLC. The list has three entries for this type. "Glasflügel 304C" and
                // "HPH 304C" have 104, and "HPH 304 C Wasp" has 105.
                olc_handicap: Some(104.),
                wing_area: Some(m2(WING_AREA)),
                // C manual, page 5-3. The manual gives 60 km/h at 350 kg. This is too
                // low for the speeds of 75 km/h at 400 kg and 81 km/h at 450 kg.
                stall_speed: Some(StallSpeed {
                    speed: kmh(81.),
                    mass: Some(kg(450.)),
                }),
                // C manual, page 2-3
                min_approach_speed: Some(kmh(85.)),
                // C manual, page 2-1
                vra: Some(kmh(200.)),
                va: Some(kmh(200.)),
                vne: VNE,
                // C manual, page 4-10
                max_airbrake_speed: Some(kmh(250.)),
                // C manual, page 1-4. The type belongs to the standard class.
                flaps: Some(Flaps::None),
                // C manual, page 2-4
                center_of_gravity_limits: center_of_gravity_limits(325.),
                // Johnson report and Wasp web page, diagram with the glide ratio at
                // 7.23 lb/ft². The manual has no polar (page 5-4). The web page also
                // gives a best glide ratio of 43, but the report measured 40.
                // The test aircraft had winglets.
                polar: Polar::from_points(
                    [
                        (kt(50.3), mps(0.64)),
                        (kt(65.6), mps(0.93)),
                        (kt(91.2), mps(2.47)),
                    ],
                    kg(35.3 * WING_AREA),
                ),
                ..BASE
            }],
            ..SAILPLANE
        },
        Preset {
            id: "hph-304-cz",
            name: "HpH 304 CZ",
            alternative_names: &["Glasflügel 304 CZ", "304 CZ"],
            typical_empty_mass: Some(kg(235.)),
            configurations: &[PresetConfiguration {
                id: "default",
                weglide_id: Some(38),
                // DMSt, page 3
                dmst_index: Some(110.),
                // OLC
                olc_handicap: Some(110.),
                wing_area: Some(m2(WING_AREA)),
                stall_speed: STALL_SPEED_15M,
                // EASA.A.030, page 5
                vra: Some(kmh(200.)),
                va: Some(kmh(200.)),
                vne: VNE,
                flaps: FLAPS,
                // EASA.A.030, page 6
                center_of_gravity_limits: center_of_gravity_limits(325.),
                ..BASE
            }],
            ..SAILPLANE
        },
        Preset {
            id: "hph-304-cz-17",
            name: "HpH 304 CZ-17",
            alternative_names: &["Glasflügel 304 CZ-17"],
            typical_empty_mass: Some(kg(235.)),
            configurations: &[
                PresetConfiguration {
                    id: "15m",
                    name: Some("15 m"),
                    weglide_id: Some(38),
                    // DMSt, page 3
                    dmst_index: Some(110.),
                    // OLC
                    olc_handicap: Some(110.),
                    wing_area: Some(m2(WING_AREA)),
                    stall_speed: STALL_SPEED_15M,
                    ..CZ_17
                },
                PresetConfiguration {
                    id: "17m",
                    name: Some("17.4 m"),
                    weglide_id: Some(121),
                    // DMSt, page 2
                    dmst_index: Some(112.),
                    // OLC
                    olc_handicap: Some(112.),
                    // EASA.A.030, page 9
                    wing_area: Some(m2(10.68)),
                    polar: Polar::from_coefficients((1.38, -1.9, 1.16), kg(346.)),
                    ..CZ_17
                },
            ],
            ..SAILPLANE
        },
    ],
};
