use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, FlapSetting, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne, WaterTank,
};

// Sources:
//
// - "LBA 282": German type certificate data sheet 282, issue 4, March 1984
// - "G30EU": FAA type certificate data sheet G30EU, revision 1, February 2022
// - "Manual": Flight and Operations Manual ASW 17, May 1976. Page 9a is from November
//   1974. Only the pages in the technical notes (TN) of the manufacturer were available.
//   The comments name the technical note of each page.
// - "TN 8": Technical note 8, June 1976, which introduces the manual of May 1976
// - "Web page": ASW 17, Alexander Schleicher, retrieved on 2026-12-15
// - "Brochure": ASW 17, Alexander Schleicher, without a date, for 570 kg
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// The datum is the leading edge of the wing at the root rib.
//
// The sources do not give the approach speed, the maximum landing gear speed, the switch
// speeds of the flaps, and the dump time and the arm of the water.
//
// The preset has the limits without the optional TN 8. With TN 8, the maximum takeoff mass
// is 610 kg and VNE is 250 km/h (LBA 282, page 3). The maneuvering speed, the maximum
// aerotow speed, and the limit for the flap settings 2 and 3 are then 180 km/h (manual,
// page 6, TN 8).
//
// The ASW 17 S with longer tips is not in the presets, because no source gives its polar.
// EASA.SAS.A.117 permits it only for serial number 17028. Winglets have no configuration,
// because only OLC distinguishes them, with a handicap of 116.

/// The wing area in m², which converts the wing loading to a mass. Web page.
const WING_AREA: f64 = 14.84;

const fn flap(name: &'static str, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: Some(kmh(max_speed)),
    }
}

pub(crate) const FAMILY: Family = Family {
    name: "ASW 17",
    presets: &[Preset {
        id: "asw-17",
        name: "ASW 17",
        // G30EU, page 1
        seats: Some(Seats::One {
            arm: Some(mm(-26.5 * 25.4)),
        }),
        baggage_arm: Some(mm(6.5 * 25.4)),
        // Manual, page 9a (TN 2). The holder in front of the pedals is an option. No source
        // gives its arm. The page says only that a plate has three times the effect of the
        // same mass in the seat.
        trim_ballast: Some(TrimBallast {
            name: "Nose",
            max_mass: kg(7.),
            piece_mass: Some(kg(1.)),
            arm: None,
        }),
        engine: Some(Engine::None),
        typical_empty_mass: Some(kg(415.)),
        configurations: &[PresetConfiguration {
            id: "default",
            weglide_id: Some(426),
            // DMSt, page 1
            dmst_index: Some(115.),
            // OLC
            olc_handicap: Some(115.),
            wing_area: Some(m2(WING_AREA)),
            // LBA 282, page 2
            max_takeoff_mass: Some(kg(570.)),
            // Manual, page 15 (TN 8), flap setting 4. It is 74 km/h for 610 kg.
            stall_speed: Some(StallSpeed {
                speed: kmh(66.),
                mass: Some(kg(500.)),
            }),
            // LBA 282, page 2. It does not give an altitude for VNE.
            vne: Some(Vne {
                speed: kmh(240.),
                constant_up_to: None,
                table: &[],
            }),
            max_winch_launch_speed: Some(kmh(120.)),
            max_aerotow_speed: Some(kmh(170.)),
            // G30EU, page 3, which gives 92 kt as the maneuvering speed
            va: Some(kmh(170.)),
            // The maneuvering speed. G30EU, page 1, and the brochure permit VNE in rough
            // air. The preset uses the lower speed, because the yellow arc starts at the
            // maneuvering speed (manual, page 6, for the aircraft with TN 8).
            vra: Some(kmh(170.)),
            // G30EU, page 1, which gives 130 kt for the airbrakes and for VNE
            max_airbrake_speed: Some(kmh(240.)),
            // G30EU, page 1, which gives 130 kt, 92 kt, and 81 kt
            flaps: Some(Flaps::Settings {
                reference_mass: None,
                settings: &[
                    flap("1", 240.),
                    flap("2", 170.),
                    flap("3", 170.),
                    flap("4", 150.),
                ],
            }),
            // LBA 282, page 2
            center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(
                CenterOfGravityRange {
                    forward: mm(340.),
                    aft: mm(460.),
                },
            )),
            // Web page. The manual, page 6 (TN 8), gives 40 to 90 kg, but the table on page 10
            // shows that the full tanks have more than 95 L.
            water_tanks: Some(&[WaterTank {
                name: "Wing",
                capacity: liters(100.),
                dump_time: None,
                arm: None,
            }]),
            // Web page, curve for a wing loading of 33 kg/m²
            ..PresetConfiguration::with_polar(Polar::from_points(
                [
                    (kmh(90.), mps(0.53)),
                    (kmh(130.), mps(0.86)),
                    (kmh(170.), mps(1.62)),
                ],
                kg(33. * WING_AREA),
            ))
        }],
        ..Preset::EMPTY
    }],
};
