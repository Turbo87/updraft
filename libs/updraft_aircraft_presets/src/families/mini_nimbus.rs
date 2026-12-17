use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, FlapSetting, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, Vne, WaterTank,
};

// Sources:
//
// - "HS 7 manual": Flight and Service Manual Mini-Nimbus HS 7, April 1977, with
//   changed pages up to February 2008
// - "B manual": Flight and Service Manual Mini-Nimbus B, July 1979, with changed
//   pages up to November 1985
// - "C manual": Flight and Service Manual Mini-Nimbus C, September 1978, without
//   changed pages
// - "Company page": Page about the Mini-Nimbus in the company history on the website of
//   Schempp-Hirth, archived on 2002-03-28
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-13, which has no page numbers
//
// A page number without the name of a manual is valid for all three manuals.
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The DMSt list and WeGlide do not distinguish the variants. The OLC list also
// has an entry with winglets. There is no configuration for them, because the
// DMSt list and WeGlide do not have them, and no source gives their polar.

const WING_AREA: f64 = 9.86;

/// The polar of all variants for a wing loading of 34.5 kg/m², with the best flap
/// setting at each speed.
///
/// HS 7 manual and B manual, diagram in the appendix. It is valid for the B and
/// the C. For the HS 7, it contains only the curve for low speeds, which has the
/// same sink rate at 90 km/h, and it refers to the B and the C for high speeds.
///
/// The C manual is older than the B manual, and its diagram has a higher sink rate
/// at 130 km/h. It is not in use, because the diagram in the B manual contains
/// measured values up to 120 km/h and values from comparison flights above.
const POLAR: Polar = Polar::from_points(
    [
        (kmh(90.), mps(0.62)),
        (kmh(130.), mps(1.01)),
        (kmh(170.), mps(1.9)),
    ],
    kg(34.5 * WING_AREA),
);

/// The values that all variants share.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    weglide_id: Some(52),
    wing_area: Some(m2(WING_AREA)),
    // DMSt, page 3
    dmst_index: Some(107.),
    // OLC
    olc_handicap: Some(107.),
    // HS 7 manual and C manual, page 4 (capacity), and HS 7 manual, page 33, B manual
    // and C manual, page 33b (dump time).
    //
    // Modification bulletin 328-8 changed the tanks of the HS 7 and the B (page 3 of
    // the two manuals). The B manual gives only the capacity of the old tanks, 125 L,
    // so the B uses the capacity of the HS 7 and the C. The HS 7 has the new tanks
    // from serial number 82 (page 3). The B has the old tanks up to number 82 (page 9)
    // or 83 (page 4).
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(190.),
        dump_time: Some(seconds(240)),
        arm: None,
    }]),
    // Page 5
    vra: Some(kmh(200.)),
    va: Some(kmh(200.)),
    max_winch_launch_speed: Some(kmh(150.)),
    max_aerotow_speed: Some(kmh(180.)),
    // Page 32
    max_airbrake_speed: Some(kmh(250.)),
    ..PresetConfiguration::with_polar(POLAR)
};

/// V<sub>NE</sub> of the HS 7 and the B. HS 7 manual and B manual, page 5.
const VNE_HS_7_B: Option<Vne> = Some(Vne {
    speed: kmh(250.),
    constant_up_to: Some(meters(3000.)),
    table: &[(meters(6000.), kmh(223.)), (meters(10000.), kmh(177.))],
});

/// C manual, page 5
const VNE_C: Option<Vne> = Some(Vne {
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

/// The stall speed with the landing flap and retracted airbrakes. Page 30.
///
/// The presets use the higher mass, although the lower mass is closer to the mass
/// of the polar. The speeds at the lower mass are 59 km/h at 350 kg for the HS 7,
/// and 62 km/h at 335 kg for the B and the C. They are too low for the speeds at
/// the higher mass.
const fn stall_speed(speed: f64, mass: f64) -> Option<StallSpeed> {
    Some(StallSpeed {
        speed: kmh(speed),
        mass: Some(kg(mass)),
    })
}

/// The flap settings for a wing loading of 33 kg/m², which page 29 gives for the
/// flight performance. Page 5 (maximum speeds) and page 29 (switch speeds).
const fn flaps(settings: &'static [FlapSetting]) -> Option<Flaps> {
    Some(Flaps::Settings {
        reference_mass: Some(kg(33. * WING_AREA)),
        settings,
    })
}

const fn flap(name: &'static str, switch_speed: Option<f64>, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: match switch_speed {
            Some(speed) => Some(kmh(speed)),
            None => None,
        },
        max_speed: Some(kmh(max_speed)),
    }
}

/// The HS 7 manual gives the same speed range for +6 and +10, so its lower end is
/// the switch speed of +10. It recommends +6 for turbulent thermals.
const FLAPS_HS_7: Option<Flaps> = flaps(&[
    flap("-7", Some(160.), 250.),
    flap("-4", Some(110.), 250.),
    flap("0", Some(80.), 180.),
    flap("+6", None, 180.),
    flap("+10", Some(70.), 180.),
]);

const FLAPS_B_C: Option<Flaps> = flaps(&[
    flap("-7", Some(160.), 250.),
    flap("-4", Some(110.), 250.),
    flap("0", Some(80.), 180.),
    flap("+8", Some(70.), 180.),
]);

/// Page 10
const fn center_of_gravity_limits(aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(220.),
        aft: mm(aft),
    }))
}

/// The loading of all variants.
const LOADING: Preset = Preset {
    alternative_names: &["Mini Nimbus"],
    // Page 8
    seats: Some(Seats::One {
        arm: Some(mm(-550.)),
    }),
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "Mini Nimbus",
    presets: &[
        Preset {
            id: "mini-nimbus-hs-7",
            name: "Mini Nimbus HS 7",
            // The page numbers are valid for the HS 7 manual.
            typical_empty_mass: Some(kg(235.)),
            configurations: &[PresetConfiguration {
                // Page 8
                max_takeoff_mass: Some(kg(450.)),
                stall_speed: stall_speed(72., 450.),
                // Page 12
                min_approach_speed: Some(kmh(85.)),
                vne: VNE_HS_7_B,
                flaps: FLAPS_HS_7,
                center_of_gravity_limits: center_of_gravity_limits(355.),
                ..BASE
            }],
            ..LOADING
        },
        Preset {
            id: "mini-nimbus-b",
            name: "Mini Nimbus B",
            // The page numbers are valid for the B manual.
            typical_empty_mass: Some(kg(235.)),
            configurations: &[PresetConfiguration {
                // Page 8
                max_takeoff_mass: Some(kg(450.)),
                stall_speed: stall_speed(75., 450.),
                // Page 12
                min_approach_speed: Some(kmh(85.)),
                vne: VNE_HS_7_B,
                flaps: FLAPS_B_C,
                center_of_gravity_limits: center_of_gravity_limits(380.),
                ..BASE
            }],
            ..LOADING
        },
        Preset {
            id: "mini-nimbus-c",
            name: "Mini Nimbus C",
            // Company page
            typical_empty_mass: Some(kg(235.)),
            // The page numbers are valid for the C manual.
            configurations: &[PresetConfiguration {
                // Page 8
                max_takeoff_mass: Some(kg(500.)),
                stall_speed: stall_speed(78., 500.),
                // Page 12
                min_approach_speed: Some(kmh(90.)),
                vne: VNE_C,
                flaps: FLAPS_B_C,
                center_of_gravity_limits: center_of_gravity_limits(380.),
                ..BASE
            }],
            ..LOADING
        },
    ],
};
