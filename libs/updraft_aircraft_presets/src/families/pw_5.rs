use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Engine, Family, Flaps, Polar, Preset,
    PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
};

// Sources:
//
// - "Smyk manual": Sailplane Flight Manual PW-5 "Smyk", PW-5/IWL/III/97, March 1997,
//   English edition in knots, for serial numbers from 17.07.010
// - "1994 manual": Sailplane Flight Manual PW-5 "Smyk", PW-5/IWL/II/94, March 1994,
//   English edition, for serial numbers up to 17.07.009
// - "B1 manual": Manual de voo B1-PW-5, B1-PW-5/IWL/I/2001, June 2001, Portuguese edition
//   without revision 1 of February 2004, which was not available
// - "EASA.A.087": Type certificate data sheet EASA.A.087, issue 02, April 2008 (PW-5 Smyk)
// - "EASA.A.449": Type certificate data sheet EASA.A.449, issue 01, March 2007 (B1-PW-5
//   and B1-PW-5D)
// - "BGA sheet": BGA glider data sheet PW-5 (Smyk), September 2002. The British Gliding
//   Association (BGA) made it from the manuals.
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-15, which has no page numbers
//
// The datum of all arms is the leading edge of the wing at the root rib.
//
// The B1-PW-5D is not a separate preset. It differs from the B1-PW-5 only in the type and
// the position of the lower launching hook (EASA.A.449, page B-2).

/// The values that both variants share.
///
/// The B1-PW-5 is a version of the PW-5 Smyk with some changes to the construction, which
/// another manufacturer built under a license (EASA.A.449, page A-2). The landing gear is
/// fixed, so it has no maximum speed.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    weglide_id: Some(213),
    // EASA.A.087, page 4, and EASA.A.449, page A-2
    wing_area: Some(m2(10.16)),
    // DMSt, page 6. The DMSt and OLC lists contain only the name "PW 5".
    dmst_index: Some(85.),
    // OLC
    olc_handicap: Some(85.),
    // Smyk manual, page 2.4, and B1 manual, page 17
    max_takeoff_mass: Some(kg(300.)),
    // EASA.A.087, page 4, and EASA.A.449, page A-2, describe no water tanks and no flaps.
    water_tanks: Some(&[]),
    flaps: Some(Flaps::None),
    // EASA.A.087, page 4, and B1 manual, page 16. The Smyk manual, page 2.2, gives the same
    // speeds in knots.
    vra: Some(kmh(150.)),
    va: Some(kmh(150.)),
    max_winch_launch_speed: Some(kmh(120.)),
    max_aerotow_speed: Some(kmh(150.)),
    // Smyk manual, page 4.10, and B1 manual, page 35, which permit the extension in the
    // whole speed range. This is up to 225 km/h for older aircraft (1994 manual, page 4.10).
    // The pilot can retract the airbrakes only below 150 km/h.
    max_airbrake_speed: Some(kmh(213.)),
    // EASA.A.087, page 5, and EASA.A.449, page A-2. The B1 manual, page 17, prints 232.5 mm
    // for the forward limit, but its value of 20 % of the mean chord is equal to 235 mm.
    center_of_gravity_limits: Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(235.),
        aft: mm(410.),
    })),
    // 1994 manual, page 5.4, and B1 manual, page 41. The Smyk manual, page 5.4, shows the
    // same curves in knots. The curve for 250 kg ends at 167 km/h. The manuals also have a
    // curve for 300 kg.
    ..PresetConfiguration::with_polar(Polar::from_points(
        [
            (kmh(90.), mps(0.79)),
            (kmh(130.), mps(1.78)),
            (kmh(160.), mps(3.22)),
        ],
        kg(250.),
    ))
};

/// The loading of both variants.
///
/// The arm of the baggage is empty, because no available source gives it.
const LOADING: Preset = Preset {
    // BGA sheet, for the rear position of the back rest. The sheet also prints 8.98 in for
    // this position, which is 228 mm. The arm is -281 mm for the front position, which is
    // mandatory for a pilot below 60 kg with the parachute (Smyk manual, page 2.6). The
    // sheet is for the PW-5 Smyk. The B1-PW-5 has the same limits for the center of gravity
    // and for the mass of the pilot (B1 manual, pages 17, 19, and 20).
    seats: Some(Seats::One {
        arm: Some(mm(-223.)),
    }),
    // EASA.A.087, page 4, and EASA.A.449, page A-2, describe no engine.
    engine: Some(Engine::None),
    ..Preset::EMPTY
};

pub(crate) const FAMILY: Family = Family {
    name: "PW-5",
    presets: &[
        Preset {
            id: "pw-5-smyk",
            name: "PW-5 Smyk",
            alternative_names: &["PW-5", "PZL PW-5"],
            // A supplement to the flight manual describes a special ballast (EASA.A.087,
            // page 6). It was not available.
            trim_ballast: None,
            typical_empty_mass: Some(kg(190.)),
            configurations: &[PresetConfiguration {
                // Smyk manual, page 5.3, for a pilot from 55 to 90 kg. It is 35 kt for a
                // heavier pilot. The manual gives no mass of the aircraft. The
                // airspeed indicator shows a low value at this speed, because 31 kt are
                // about 37 kt of calibrated airspeed (page 5.2). Older aircraft have another
                // calibration and a stall speed of 67 km/h (1994 manual, pages 5.2 and 5.3).
                stall_speed: Some(StallSpeed {
                    speed: kt(31.),
                    mass: None,
                }),
                // Smyk manual, page 4.10
                min_approach_speed: Some(kt(51.)),
                // EASA.A.087, page 4, for serial numbers from 17.07.010. The table has
                // steps, for example 194 km/h from 3000 to 5000 m. Older aircraft have a
                // VNE of 225 km/h up to 3000 m. The calculated speeds are up to 6 km/h
                // lower than the table.
                vne: Some(Vne {
                    speed: kmh(213.),
                    constant_up_to: Some(meters(3000.)),
                    table: &[
                        (meters(5000.), kmh(194.)),
                        (meters(7000.), kmh(176.)),
                        (meters(9000.), kmh(158.)),
                        (meters(11000.), kmh(141.)),
                    ],
                }),
                ..BASE
            }],
            ..LOADING
        },
        Preset {
            id: "b1-pw-5",
            name: "B1-PW-5",
            alternative_names: &["B1-PW-5D"],
            // B1 manual, pages 10 and 17. The holder is below the horizontal tail. No
            // available source gives its arm. A second holder below the seat is for the
            // minimum mass in competitions. It has seven pieces of 6 kg and one of 5.4 kg
            // (page 9).
            trim_ballast: Some(TrimBallast {
                name: "Tail",
                max_mass: kg(4.),
                piece_mass: Some(kg(1.)),
                arm: None,
            }),
            typical_empty_mass: Some(kg(190.)),
            configurations: &[PresetConfiguration {
                // B1 manual, page 40, for a pilot from 55 to 90 kg. It is 73 km/h for a
                // heavier pilot. The manual gives no mass of the aircraft.
                stall_speed: Some(StallSpeed {
                    speed: kmh(67.),
                    mass: None,
                }),
                // B1 manual, page 35
                min_approach_speed: Some(kmh(95.)),
                // B1 manual, page 16, and EASA.A.449, page A-2. Both give no decrease with
                // altitude. The manual prohibits flights above 5000 m (page 20), but
                // EASA.A.449 permits them up to 11000 m (page A-3).
                vne: Some(Vne {
                    speed: kmh(213.),
                    constant_up_to: None,
                    table: &[],
                }),
                ..BASE
            }],
            ..LOADING
        },
    ],
};
