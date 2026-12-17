use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, FlapSetting, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "Manual": Flight and Service Manual Glasflügel Mosquito, January 1977, English
//   edition, with amendments up to March 2004
// - "TN 303-27": Technical note 303-27 of Glasfaser-Flugzeug-Service, May 2024, about
//   the winglets
// - "Glasfaser-Flugzeug-Service": the page about the Mosquito on the website of
//   Glasfaser-Flugzeug-Service, which supports the type, retrieved 2026-12-14
// - "EASA.A.241": Type certificate data sheet EASA.A.241, issue 06, October 2025
// - "LBA 318 B": the LBA data sheet 318 for the Mosquito B, issue 7, November 1990
// - "G38EU": FAA type certificate data sheet G38EU for the Mosquito, June 1978
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-14, which has no page numbers
//
// All arms have the same datum: the leading edge of the wing, 425 mm from the center
// line.
//
// The manual of the Mosquito B was not available. Its drawings are the ones of the
// Mosquito with a supplement, and the only different part that the data sheet names is
// the smaller horizontal tail (LBA 318 B, page 2). The values of the wing, the water
// tanks, and the cockpit therefore come from the sources of the Mosquito.
//
// The DMSt list, the OLC list, and WeGlide do not distinguish the two variants. They
// also have a Mosquito with 17 m. It is missing here, because EASA.A.241 permits only
// 15 m (pages 56 and 59), and no source gives a polar.

/// Glasfaser-Flugzeug-Service
const WING_AREA: f64 = 9.86;

/// The values that both variants and both tips share.
const BASE: PresetConfiguration = PresetConfiguration {
    wing_area: Some(m2(WING_AREA)),
    // Manual, page 13, and EASA.A.241, pages 56 and 60
    max_takeoff_mass: Some(kg(450.)),
    // Manual, page 6 (capacity) and page 31 (dump time), and G38EU, page 1 (arm)
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(115.),
        dump_time: Some(seconds(240)),
        arm: Some(mm(12.44 * 25.4)),
    }]),
    // Manual, page 29, for the flap setting +2
    stall_speed: Some(StallSpeed {
        speed: kmh(68.),
        mass: Some(kg(350.)),
    }),
    // Manual, page 14. Page 34 gives 80 km/h as the minimum, and 85 to 90 km/h as the
    // normal approach speed at 380 kg.
    min_approach_speed: Some(kmh(85.)),
    // Manual, page 10, and EASA.A.241, pages 56 and 59
    vra: Some(kmh(200.)),
    va: Some(kmh(200.)),
    max_winch_launch_speed: Some(kmh(150.)),
    max_aerotow_speed: Some(kmh(150.)),
    // Manual, page 30. This is the limit for emergencies.
    max_airbrake_speed: Some(kmh(250.)),
    // Manual, page 10, and EASA.A.241, pages 56 and 59. The manual gives no recommended
    // speed ranges.
    flaps: Some(Flaps::Settings {
        reference_mass: None,
        settings: &[
            flap("-2", 250.),
            flap("-1", 250.),
            flap("0", 250.),
            flap("+1", 200.),
            flap("+2", 200.),
        ],
    }),
    // Manual, page 60. The curve for 33 kg/m² comes from comparison flights with a
    // Standard Cirrus B.
    //
    // The points are not at 90, 130, and 170 km/h, because the quadratic curve would then
    // have a best glide ratio of 43.5 at 72 km/h. The diagram gives 41.2, and these points
    // give 40.9. The quadratic curve is within 0.03 m/s of the printed curve from 80 to
    // 180 km/h.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(85.), mps(0.578)),
            (kmh(120.), mps(0.955)),
            (kmh(180.), mps(2.14)),
        ],
        kg(33. * WING_AREA),
    ))
};

const fn flap(name: &'static str, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: Some(kmh(max_speed)),
    }
}

const MOSQUITO: PresetConfiguration = PresetConfiguration {
    // Manual, page 10. The placard (page 26) has fewer steps, for example 210 km/h from
    // 4000 m to 7300 m.
    vne: Some(Vne {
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
    }),
    // Manual, page 13, and EASA.A.241, page 57
    center_of_gravity_limits: center_of_gravity_limits(235., 360.),
    ..BASE
};

const MOSQUITO_B: PresetConfiguration = PresetConfiguration {
    // EASA.A.241, page 59. The certificate does not say how VNE decreases with altitude.
    // The table of the Mosquito is a limit against flutter (manual, page 10), so it is
    // not valid for another horizontal tail.
    vne: Some(Vne {
        speed: kmh(250.),
        constant_up_to: None,
        table: &[],
    }),
    // EASA.A.241, page 60
    center_of_gravity_limits: center_of_gravity_limits(200., 325.),
    ..BASE
};

const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

const fn with_standard_tips(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "default",
        name: Some("Standard tips"),
        weglide_id: Some(53),
        // DMSt, page 3
        dmst_index: Some(107.),
        // OLC
        olc_handicap: Some(107.),
        ..configuration
    }
}

/// Adds the winglets of TN 303-27.
///
/// The limits stay the same, because TN 303-27 does not change the pages of the manual
/// that contain them, and EASA.A.241, pages 57 and 60, permits the winglets without other
/// limits. No available source gives a polar, a wing area, or a stall speed with winglets,
/// so these values are the ones of the standard tips.
const fn with_winglets(configuration: PresetConfiguration) -> PresetConfiguration {
    PresetConfiguration {
        id: "winglets",
        name: Some("Winglets"),
        weglide_id: Some(697),
        // DMSt, page 3
        dmst_index: Some(108.),
        // The OLC list has no entry with winglets.
        olc_handicap: None,
        ..configuration
    }
}

/// The loading of both variants.
///
/// The manual mentions a lead cushion for light pilots (page 13), but gives no mass.
const LOADING: Preset = Preset {
    // G38EU, page 1. This is the arm for the aft limit and a pilot of 143 lb. It is
    // -14.65 in for a pilot of 243 lb.
    seats: Some(Seats::One {
        arm: Some(mm(-17.56 * 25.4)),
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "Mosquito",
    presets: &[
        Preset {
            id: "mosquito",
            name: "Mosquito",
            alternative_names: &["H 303"],
            typical_empty_mass: Some(kg(235.)),
            configurations: &[with_standard_tips(MOSQUITO), with_winglets(MOSQUITO)],
            ..LOADING
        },
        Preset {
            id: "mosquito-b",
            name: "Mosquito B",
            alternative_names: &["Mosquito", "H 303"],
            typical_empty_mass: Some(kg(235.)),
            configurations: &[with_standard_tips(MOSQUITO_B), with_winglets(MOSQUITO_B)],
            ..LOADING
        },
    ],
};
