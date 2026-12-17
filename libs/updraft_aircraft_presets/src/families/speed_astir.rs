use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, FlapSetting, Flaps, Polar, Preset,
    PresetConfiguration, Seats, Vne,
};

// Sources:
//
// - "EASA.A.250": Type certificate data sheet EASA.A.250, issue 04, December 2011
// - "LBA 320": the LBA data sheet 320 for the Speed Astir II, issue 5, May 1986
// - "Brochure": brochure of Grob for the Speed Astir II B, 6 pages, without a date
// - "BGA sheet": BGA glider data sheet Speed Astir II & Speed Astir II B, May 2011. The
//   British Gliding Association (BGA) made it from the manufacturer's handbook of October
//   1979. The presets use it only for values that no other source gives.
// - "III manual": Flight Handbook G 102 Club Astir III, Club Astir III b, and Standard
//   Astir III, January 1981
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// The flight manuals and the maintenance manuals were not available. The current flight
// manual is revision 5 (German edition) or revision 3 (English edition), June 2003
// (technical note 320-09, April 2010).
//
// All arms have the same datum: the leading edge of the wing at the root rib.
//
// The DMSt list, the OLC list, and WeGlide do not distinguish the variants.
//
// Trim weights for pilots below 70 kg are an option (technical note 104-1, July 1979). They
// are missing, because no source gives their mass.
//
// No preset exists for a variant with 17.5 m, because the certificates permit only 15 m.

/// The values that both variants share. They have the same wing.
const SPEED_ASTIR: PresetConfiguration = PresetConfiguration {
    id: "default",
    weglide_id: Some(55),
    // DMSt, page 3
    dmst_index: Some(105.),
    // OLC
    olc_handicap: Some(105.),
    // Brochure, page 4
    wing_area: Some(m2(WING_AREA)),
    // EASA.A.250, pages 80 and 84
    max_takeoff_mass: Some(kg(515.)),
    // EASA.A.250, pages 79, 80, 83, and 84. LBA 320, page 2, is older and gives 200 km/h
    // for VRA.
    vra: Some(kmh(190.)),
    va: Some(kmh(190.)),
    max_winch_launch_speed: Some(kmh(120.)),
    max_aerotow_speed: Some(kmh(170.)),
    // EASA.A.250, pages 79 and 83, for the speed, and BGA sheet for the altitudes. The BGA
    // sheet gives each speed for a range of altitudes, but nothing from 16,500 to 19,000 ft,
    // and the last speed for "19000 +". The preset uses the last speed up to 19,000 ft, as
    // in the III manual, page 8, which has the same altitudes.
    vne: Some(Vne {
        speed: kmh(270.),
        constant_up_to: Some(feet(6500.)),
        table: &[
            (feet(10000.), kmh(256.)),
            (feet(13000.), kmh(243.)),
            (feet(16500.), kmh(230.)),
            (feet(19000.), kmh(218.)),
        ],
    }),
    // LBA 320, page 3, for the settings, and BGA sheet for the limit of the positive
    // settings. The sources give no limit for the other settings, so they have the VNE. No
    // source gives a speed range for each setting.
    flaps: Some(Flaps::Settings {
        reference_mass: None,
        settings: &[flap("-7", 270.), flap("0", 270.), flap("+10", 190.)],
    }),
    // Brochure, page 6, curve for 29 kg/m². No measured polar was available. The curve is
    // probably too good at high speeds, like other polars of Grob from this time.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.64)),
            (kmh(130.), mps(0.97)),
            (kmh(170.), mps(1.77)),
        ],
        kg(29. * WING_AREA),
    ))
};

const WING_AREA: f64 = 11.5;

const fn flap(name: &'static str, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: Some(kmh(max_speed)),
    }
}

const fn center_of_gravity(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

const fn seat(arm: f64) -> Option<Seats> {
    Some(Seats::One { arm: Some(mm(arm)) })
}

pub(crate) const FAMILY: Family = Family {
    name: "Speed Astir",
    presets: &[
        Preset {
            id: "speed-astir-ii",
            name: "Speed Astir II",
            alternative_names: &[
                "Speed Astir",
                "Speed Astir 2",
                "Grob Speed Astir",
                "Grob Speed Astir II",
                "Grob Speed Astir 2",
                "G 104",
                "G 104 Speed Astir II",
                "G 104 Speed Astir 2",
            ],
            // BGA sheet
            seats: seat(-578.),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(265.)),
            configurations: &[PresetConfiguration {
                // EASA.A.250, page 80, for the serial numbers up to 4038. The Speed Astir II
                // has the serial numbers 4001 to 4027 (technical note 320-09, page 1).
                center_of_gravity_limits: center_of_gravity(320., 490.),
                ..SPEED_ASTIR
            }],
            ..Preset::EMPTY
        },
        // The fuselage is 0.22 m longer in front of the wing (LBA 320, page 4).
        Preset {
            id: "speed-astir-ii-b",
            name: "Speed Astir II B",
            alternative_names: &[
                "Speed Astir",
                "Speed Astir 2b",
                "Grob Speed Astir",
                "Grob Speed Astir II B",
                "Grob Speed Astir 2b",
                "Grob 104 II B",
                "G 104",
                "G 104 Speed Astir II B",
                "G 104 Speed Astir 2",
            ],
            // BGA sheet
            seats: seat(-620.),
            engine: Some(Engine::None),
            typical_empty_mass: Some(kg(265.)),
            configurations: &[PresetConfiguration {
                // EASA.A.250, page 84, for the serial numbers from 4039. The limits are 320
                // to 490 mm for the serial numbers 4028 to 4038.
                center_of_gravity_limits: center_of_gravity(265., 435.),
                ..SPEED_ASTIR
            }],
            ..Preset::EMPTY
        },
    ],
};
