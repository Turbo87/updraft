use updraft_units::{Mass, Speed};

use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
    Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, Vne, WaterTank,
};

// Sources:
//
// - "EASA.A.628": Type certificate data sheet EASA.A.628, issue 01, March 2024
// - "Brochure": Selflaunching two-seater TwinShark, HpH Sailplanes, January 2023
// - "FES brochure": FES two-seater TwinShark FES, HpH Sailplanes, April 2025
// - "Design article": Aerodynamic Design of HPH TwinShark 20m, HpH Sailplanes, July 2013
// - "Presentation": HPH TwinShark, HpH Sailplanes, October 2017
// - "Product page": Product page of the HPH 304TS Twin Shark, HpH Sailplanes, retrieved
//   on 2026-12-16
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-16, which has no page numbers
//
// The page numbers of the brochures, the design article, and the presentation are the
// pages of the PDF files.
//
// No flight manual and no maintenance manual was available. The minimum approach
// speed, the airbrake limit, the altitudes for V_NE, the dump time, the trim ballast,
// and all arms are therefore empty.
//
// The stall speed is also empty. Both brochures give 68 km/h at the maximum mass. This
// needs a lift coefficient of about 2.5, which is not plausible for this wing.
//
// EASA.A.628 does not contain the FES. Its preset has only the limits of the FES
// brochure.
//
// The variant with a jet has no preset, because it is in development (product page).
// The variant with a retractable electric engine, the RES, has no preset, because the
// brochures only mention it and give no data.

/// The values that both variants share. The span is always 20 m, and no source describes
/// the wing without winglets.
///
/// No source says that the FES has the same wing. But both brochures, page 5, give the
/// same span, wing area, airfoil, and polar diagram for both variants.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    // EASA.A.628, page 5. Both brochures, page 5, give 15.3 m².
    wing_area: Some(m2(15.46)),
    // DMSt, page 8
    dmst_index: Some(119.),
    // OLC
    olc_handicap: Some(118.),
    // EASA.A.628, page 7, and FES brochure, page 5
    max_takeoff_mass: Some(kg(850.)),
    // Brochure and FES brochure, page 5. The manufacturer gives this capacity for solo
    // flights. The optional tank in the fin (EASA.A.628, page 5) has no known capacity.
    water_tanks: Some(&[WaterTank {
        name: "Wing",
        capacity: liters(240.),
        dump_time: None,
        arm: None,
    }]),
    // EASA.A.628, page 7, and FES brochure, page 5. The brochure, page 5, gives
    // 275 km/h, but it is older than the certificate. No source gives an altitude for
    // V_NE.
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: None,
        table: &[],
    }),
    ..PresetConfiguration::with_polar(POLAR)
};

/// Design article, page 2, the best flap setting at each speed. The manufacturer
/// calculated the curves. The presentation, page 23, has the same curves in a better
/// resolution, but a box covers the mass.
///
/// Both brochures, page 5, contain a newer diagram for 735 kg, which they call
/// preliminary. The polar does not use it, because its glide ratios at high speeds are
/// not plausible. It gives 49 at 160 km/h. This polar gives 41, and the measured polar of
/// the ASG 32 gives 42. The best glide ratio of the newer diagram is at 142 km/h, but the
/// tables next to it give 128 km/h.
const POLAR: Polar = Polar::from_points(
    [
        (kmh(100.), mps(0.64)),
        (kmh(130.), mps(0.77)),
        (kmh(170.), mps(1.24)),
    ],
    kg(750.),
);

/// The mass for the switch speeds of the flaps.
const FLAP_REFERENCE_MASS: Mass = kg(735.);

/// The switch speeds are the lines in the polar diagram of the brochure and the FES
/// brochure, page 5. The diagram has no lines for the settings +1, +2, and L.
const fn flap(
    name: &'static str,
    switch_speed: Option<Speed>,
    max_speed: Option<Speed>,
) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed,
        max_speed,
    }
}

const SEATS: Option<Seats> = Some(Seats::Tandem {
    front_arm: None,
    rear_arm: None,
});

pub(crate) const FAMILY: Family = Family {
    name: "Twin Shark",
    presets: &[
        Preset {
            id: "hph-304-ts",
            name: "HpH 304 TS",
            alternative_names: &["304 TS", "HpH 304 TS Twin Shark", "Twin Shark MS"],
            // Product page
            typical_empty_mass: Some(kg(495.)),
            seats: SEATS,
            // EASA.A.628, pages 5 and 6
            engine: Some(Engine::SelfLaunch(Drive::Petrol)),
            fuel: Some(Fuel {
                // EASA.A.628, page 6: usable fuel of the fuselage tank. The brochure,
                // page 4, also offers wing tanks, but EASA.A.628 does not contain them.
                capacity: Some(liters(32.)),
                // Product page
                consumption_per_hour: Some(liters(24.5)),
                arm: None,
            }),
            configurations: &[PresetConfiguration {
                weglide_id: Some(341),
                // EASA.A.628, page 7
                vra: Some(kmh(200.)),
                va: Some(kmh(190.)),
                max_winch_launch_speed: Some(kmh(150.)),
                max_aerotow_speed: Some(kmh(185.)),
                max_landing_gear_speed: Some(kmh(190.)),
                // EASA.A.628, page 7 (maximum speeds)
                flaps: Some(Flaps::Settings {
                    reference_mass: Some(FLAP_REFERENCE_MASS),
                    settings: &[
                        flap("-3", Some(kmh(189.)), Some(kmh(270.))),
                        flap("-2", Some(kmh(150.)), Some(kmh(270.))),
                        flap("-1", Some(kmh(120.)), Some(kmh(270.))),
                        flap("0", None, Some(kmh(270.))),
                        flap("+1", None, Some(kmh(200.))),
                        flap("+2", None, Some(kmh(200.))),
                        flap("L", None, Some(kmh(150.))),
                    ],
                }),
                // EASA.A.628, page 7
                center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                    CenterOfGravityRange {
                        forward: mm(299.),
                        aft: mm(515.),
                    },
                )),
                ..BASE
            }],
            ..Preset::EMPTY
        },
        Preset {
            id: "hph-304-ts-fes",
            name: "HpH 304 TS FES",
            alternative_names: &["304 TS FES", "HpH 304 TS Twin Shark FES", "Twin Shark FES"],
            // FES brochure, page 5, without the batteries
            typical_empty_mass: Some(kg(515.)),
            seats: SEATS,
            // FES brochure, page 5, the mass of two batteries of the largest size. The
            // smaller sizes have 19 kg and 25 kg for each battery. The brochure does not
            // name a standard size.
            propulsion_equipment: &[Equipment {
                name: "FES batteries",
                mass: kg(2. * 28.6),
                arm: None,
            }],
            // FES brochure, page 5
            engine: Some(Engine::Sustainer(Drive::Electric)),
            configurations: &[PresetConfiguration {
                weglide_id: Some(728),
                // The settings of the HpH 304 TS. The limits of the FES are not known.
                flaps: Some(Flaps::Settings {
                    reference_mass: Some(FLAP_REFERENCE_MASS),
                    settings: &[
                        flap("-3", Some(kmh(189.)), None),
                        flap("-2", Some(kmh(150.)), None),
                        flap("-1", Some(kmh(120.)), None),
                        flap("0", None, None),
                        flap("+1", None, None),
                        flap("+2", None, None),
                        flap("L", None, None),
                    ],
                }),
                ..BASE
            }],
            ..Preset::EMPTY
        },
    ],
};
