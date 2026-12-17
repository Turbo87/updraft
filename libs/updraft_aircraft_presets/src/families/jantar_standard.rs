use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "41A manual": Flight Manual SZD-41A, issue I, May 1975, Polish edition. The
//   available copy is a transcription without page numbers, so the comments count
//   its pages from the title page. LBA 331 names a German edition of September
//   1977, which was not available.
// - "48-1 manual": Flight Manual SZD-48-1, issue I, November 1978, English edition
// - "48-3 manual": Flight Manual SZD-48-3, issue I, February 1983, Polish edition.
//   The manufacturer's index of service publications names revision 14 of July
//   1992, which was not available.
// - "48-3 maintenance manual": Technical Description, Technical Service Manual
//   SZD-48-3, issue I, March 1983, Russian edition with changes up to March 1986
// - "EASA.A.041": Type certificate data sheet EASA.A.041, issue 01, July 2005
// - "EASA.A.319": Type certificate data sheet EASA.A.319, issue 02, November 2018
// - "LBA 331": German type certificate data sheet 331, issue 5, March 1991
// - "LBA 340": German type certificate data sheet 340 for the SZD-48-1, issue 6,
//   September 1996, and for the SZD-48-3, issue 7, January 2004
// - "BGA sheet": BGA glider data sheet SZD-48-1, April 2009. The British Gliding
//   Association (BGA) made it from the manuals, but its VNE and its forward center
//   of gravity limit are the ones of the SZD-48. The preset uses it only for the
//   arm of the pilot, because no other available source gives it.
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// Some variants and configurations are missing:
//
// - The SZD-41A with winglets: the bulletin for the winglets, BK-048/96, is not
//   valid for this type. The DMSt list has an index for it.
// - The SZD-41 with a retrofitted engine: no source gives a polar with the engine.
// - The SZD-48-3M and the SZD-48-3M1 "Brawo": the type certificate permits only one
//   aircraft of each (EASA.A.319, pages 36 and 40), and no source gives their polar.

/// The values that all variants share.
///
/// The manuals give no altitude for the constant V<sub>NE</sub>.
const fn base(polar: Polar, vne: f64) -> PresetConfiguration {
    PresetConfiguration {
        // 41A manual and 48-3 manual, page 3, and 48-1 manual, page 10
        wing_area: Some(m2(10.66)),
        // DMSt, page 5
        dmst_index: Some(100.),
        // OLC
        olc_handicap: Some(100.),
        // 41A manual, page 9, 48-1 manual, page 28, and 48-3 manual, page 11, for a
        // light pilot without water
        stall_speed: Some(StallSpeed {
            speed: kmh(68.),
            mass: None,
        }),
        vne: Some(Vne {
            speed: kmh(vne),
            constant_up_to: None,
            table: &[],
        }),
        // 41A manual, page 5, 48-1 manual, page 15, and 48-3 manual, page 6. The
        // airbrakes have no lower limit than the VNE.
        max_airbrake_speed: Some(kmh(vne)),
        flaps: Some(Flaps::None),
        ..PresetConfiguration::with_polar(polar)
    }
}

const fn range(forward: f64, aft: f64) -> CenterOfGravityRange {
    CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }
}

const SZD_41A: PresetConfiguration = PresetConfiguration {
    id: "default",
    weglide_id: Some(517),
    // 41A manual, page 4. LBA 331, page 3, gives 466 kg.
    max_takeoff_mass: Some(kg(460.)),
    // 41A manual, page 10, which gives 90 to 110 km/h
    min_approach_speed: Some(kmh(90.)),
    // 41A manual, page 5
    vra: Some(kmh(155.)),
    va: Some(kmh(155.)),
    max_winch_launch_speed: Some(kmh(110.)),
    max_aerotow_speed: Some(kmh(145.)),
    // LBA 331, page 3. 41A manual, page 4, gives the same limits as 19 to 47 % of the
    // mean aerodynamic chord. The chord has a length of 742 mm and starts 79 mm
    // behind the datum (page 3).
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(range(219., 427.))),
    // 41A manual, page 3 (capacity) and page 11 (dump time)
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(100.),
        dump_time: Some(seconds(4 * 60)),
        arm: None,
    }]),
    ..base(
        // 41A manual, page 6. The curve on page 18 agrees with this table.
        Polar::from_points(
            [
                (kmh(75.), mps(0.60)),
                (kmh(120.), mps(1.01)),
                (kmh(180.), mps(2.57)),
            ],
            kg(320.),
        ),
        // 41A manual, page 5
        245.,
    )
};

/// Adds the speeds that the SZD-48, the SZD-48-1, and the SZD-48-3 share.
const fn szd_48(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        name: Some("Standard tips"),
        // 48-1 manual, page 31, and 48-3 manual, page 12, which give 100 to 110 km/h
        min_approach_speed: Some(kmh(100.)),
        // 48-1 manual, page 15, and 48-3 manual, page 6
        vra: Some(kmh(200.)),
        va: Some(kmh(170.)),
        max_winch_launch_speed: Some(kmh(125.)),
        max_aerotow_speed: Some(kmh(150.)),
        ..configuration
    }
}

const SZD_48_1: PresetConfiguration = szd_48(PresetConfiguration {
    id: "default",
    weglide_id: Some(278),
    // 48-1 manual, page 12
    max_takeoff_mass: Some(kg(535.)),
    // EASA.A.319, page 31
    max_landing_gear_speed: Some(kmh(255.)),
    // EASA.A.319, page 32, which gives the second aft limit for 150 kg of water. The
    // 48-1 manual, page 13, gives only the first range and does not mention water.
    // LBA 340, page 3, gives 158 mm for the forward limit.
    center_of_gravity_limits: Some(CenterOfGravityLimits::ByMass(&[
        (kg(385.), range(148., 336.)),
        (kg(535.), range(148., 282.)),
    ])),
    // 48-1 manual, page 11 (capacity) and page 33 (dump time)
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(150.),
        dump_time: Some(seconds(5 * 60)),
        arm: None,
    }]),
    ..base(
        // 48-1 manual, page 18. The curve on page 52 agrees with this table.
        Polar::from_points(
            [
                (kmh(75.), mps(0.60)),
                (kmh(120.), mps(1.08)),
                (kmh(180.), mps(2.95)),
            ],
            kg(320.),
        ),
        // 48-1 manual, page 15, and EASA.A.319, page 31. LBA 340, page 3, gives
        // 240 km/h.
        285.,
    )
});

const SZD_48_3: PresetConfiguration = szd_48(PresetConfiguration {
    id: "default",
    weglide_id: Some(519),
    // 48-3 manual, page 4
    max_takeoff_mass: Some(kg(540.)),
    // EASA.A.041, page 4
    max_landing_gear_speed: Some(kmh(250.)),
    // EASA.A.041, page 5, which gives the second aft limit for 150 kg of water. The
    // 48-3 manual, page 4, gives only the first range, also with water. LBA 340, page
    // 3, gives 148 to 336 mm.
    center_of_gravity_limits: Some(CenterOfGravityLimits::ByMass(&[
        (kg(390.), range(141., 330.)),
        (kg(540.), range(141., 280.)),
    ])),
    // 48-3 manual, page 4 (capacity) and page 13 (dump time)
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(150.),
        dump_time: Some(seconds(7 * 60)),
        arm: None,
    }]),
    ..base(
        // 48-3 manual, page 7. The first point is the best glide ratio of 40. The curve
        // on page 21 agrees with this table.
        Polar::from_points(
            [
                (kmh(95.), mps(95. / 3.6 / 40.)),
                (kmh(120.), mps(0.87)),
                (kmh(180.), mps(2.24)),
            ],
            kg(326.),
        ),
        // 48-3 manual, page 6, and EASA.A.041, page 4. LBA 340, page 3, gives 240 km/h.
        285.,
    )
});

/// Adds the winglets of bulletin BK-048/96 to a configuration.
///
/// The type certificates permit the winglets and give no other limits for them
/// (EASA.A.319, pages 27 and 31, EASA.A.041, page 4, and LBA 340, page 5). No
/// source gives a polar, a wing area, or a stall speed with winglets, so these
/// values are the ones of the standard tips.
const fn winglets(configuration: PresetConfiguration, weglide_id: u32) -> PresetConfiguration {
    PresetConfiguration {
        id: "winglets",
        name: Some("Winglets"),
        weglide_id: Some(weglide_id),
        // DMSt, page 5
        dmst_index: Some(101.),
        // OLC
        olc_handicap: Some(101.),
        ..configuration
    }
}

pub(crate) const FAMILY: Family = Family {
    name: "Jantar Standard",
    presets: &[
        Preset {
            id: "jantar-standard",
            name: "Jantar Standard",
            alternative_names: &[
                "SZD-41A Jantar Standard",
                "SZD-41 Jantar Std",
                "SZD-41A Jantar",
                "SZD-41A",
                "Jantar Std",
                "Std Jantar",
            ],
            // 41A manual, page 3
            typical_empty_mass: Some(kg(252.)),
            seats: Some(Seats::One { arm: None }),
            engine: Some(Engine::None),
            configurations: &[SZD_41A],
            ..Preset::EMPTY
        },
        // This preset has the limits of the SZD-48-1 and covers these variants:
        //
        // - The SZD-48, which is older (serial numbers W-846 to W-890). Its VNE is only
        //   255 km/h, and its forward center of gravity limit is 158 mm (EASA.A.319,
        //   pages 27 to 29). Its other limits in the type certificate are the same.
        //   Bulletin BE-03/78 describes the modification to an SZD-48-1.
        // - The SZD-48M and the SZD-48-1M, which differ only in the canopy (EASA.A.319,
        //   pages 27 and 31).
        Preset {
            id: "jantar-standard-2",
            name: "Jantar Standard 2",
            alternative_names: &[
                "SZD-48 Jantar Std 2",
                "SZD-48-1 Jantar Std 2",
                "SZD-48-1 Jantar Standard 2",
                "SZD-48",
                "SZD-48-1",
                "Jantar Std 2",
                "Jantar Std 2 WL",
                "Std Jantar 2",
            ],
            // BGA sheet. The limits in EASA.A.319, pages 31 and 32, and the minimum load
            // in the cockpit (48-1 manual, page 12) give the same arm. It is therefore the
            // arm of a light pilot, who uses the front positions of the back rest.
            seats: Some(Seats::One {
                arm: Some(mm(-695.)),
            }),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(265.)),
            configurations: &[SZD_48_1, winglets(SZD_48_1, 506)],
            ..Preset::EMPTY
        },
        Preset {
            id: "jantar-standard-3",
            name: "Jantar Standard 3",
            alternative_names: &[
                "SZD-48-3 Jantar Std 3",
                "SZD-48-3 Jantar Standard 3",
                "SZD-48-3",
                "Jantar Std 3",
                "Jantar Std 3 WL",
            ],
            // 48-3 maintenance manual, page 33, which gives a tolerance of ±65 mm. The back
            // rest has six positions (48-3 manual, page 9).
            seats: Some(Seats::One {
                arm: Some(mm(-670.)),
            }),
            // The same page, for the central compartment beside the spar. The rear
            // compartment has an arm of 930 mm.
            baggage_arm: Some(mm(170.)),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(274.)),
            configurations: &[SZD_48_3, winglets(SZD_48_3, 520)],
            ..Preset::EMPTY
        },
    ],
};
