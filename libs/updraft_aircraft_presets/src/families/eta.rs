use crate::units::*;
use crate::{
    CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Family, FlapSetting, Flaps, Fuel,
    Polar, Preset, PresetConfiguration, Seats, Vne,
};
use updraft_units::Speed;

// Sources:
//
// - "EASA.A.131": Type certificate data sheet EASA.A.131, issue 02, November 2022
// - "Idaflieg": Wende and Pätzold, Ergebnisse der Flugleistungsvermessung 2002/2003,
//   ZLR-Forschungsbericht 2003-07
// - "Leichtwerk web page": page about the performance of the Eta, Leichtwerk, June 2002
// - "Idaflieg list": list of measured aircraft, web page of Idaflieg, retrieved on
//   2026-12-16
// - "BFU bulletin": Bulletin of the German accident investigation authority BFU, May 2012,
//   which contains excerpts from the NimEta flight manual of that time
// - "Streifeneder web page": page about special projects, Glasfaser-Flugzeug-Service,
//   retrieved on 2026-12-16
// - "Engine web page": product page of the engine Solo 2625 02, Binder Motorenbau,
//   retrieved on 2026-12-16
// - "DMSt": DAeC Indexliste DMSt 2027
// - "OLC": OLC handicap list of 2026-12-16, which has no page numbers
//
// The flight manuals and the maintenance manuals of the variants were not available. The
// sources do not give the stall speed, the approach speed, the maximum airbrake speed, the
// switch speeds of the flaps, the usable fuel, and the arms. No source mentions water tanks,
// but no source excludes them.
//
// The NimEta is in this family, because it has the span and wing area of the Eta and the
// same type certificate. Its fuselage comes from the Nimbus 4 (BFU bulletin, page 43).

/// The square root of 850 kg / 950 kg.
const SPEED_FACTOR: f64 = 0.9459;

/// A point of a polar for 950 kg, converted to 850 kg.
const fn point(speed: f64, sink_rate: f64) -> (Speed, Speed) {
    (kmh(speed * SPEED_FACTOR), mps(sink_rate * SPEED_FACTOR))
}

/// Idaflieg, page 76, measured with the first prototype of the Eta. The points are on the
/// envelope of the curves for the flap settings 0, -1, and -2.
///
/// The curves are for 950 kg, which is more than the maximum takeoff mass. The polar is
/// therefore converted to 850 kg. Its best glide ratio is 62, the same as the maximum of the
/// measured curves. The report (page 69) calls the result not yet satisfactory, because
/// some speed ranges have no measurements. An older evaluation of the flights in 2001 has a
/// maximum of 70 (diagram on the Leichtwerk web page).
const POLAR: Polar = Polar::from_points(
    [point(105., 0.475), point(135., 0.699), point(175., 1.211)],
    kg(850.),
);

const fn flap(name: &'static str, max_speed: f64) -> FlapSetting {
    FlapSetting {
        name,
        switch_speed: None,
        max_speed: Some(kmh(max_speed)),
    }
}

/// The flap settings with their maximum speeds.
///
/// EASA.A.131, pages 6 and 10, gives a limit only for +1, +2, and L. The BFU bulletin, page
/// 44, names the other settings, with VNE as their limit. Idaflieg, page 70, names the same
/// settings except L for the Eta.
const fn flaps(vne: f64) -> [FlapSetting; 7] {
    [
        flap("-3", vne),
        flap("-2", vne),
        flap("-1", vne),
        flap("0", vne),
        flap("+1", 180.),
        flap("+2", 180.),
        flap("L", 135.),
    ]
}

const fn vne(speed: f64) -> Option<Vne> {
    // The certificate does not say how the speed decreases with altitude.
    Some(Vne {
        speed: kmh(speed),
        constant_up_to: None,
        table: &[],
    })
}

/// The datum is the leading edge of the wing at 1000 mm from the plane of symmetry.
const fn center_of_gravity_limits(forward: f64, aft: f64) -> Option<CenterOfGravityLimits> {
    Some(CenterOfGravityLimits::AllMasses(CenterOfGravityRange {
        forward: mm(forward),
        aft: mm(aft),
    }))
}

/// The values that both variants share.
///
/// The limits come from EASA.A.131, page 6 for the Eta and page 10 for the `EtaN4`. The
/// certificate does not permit winch launches.
const BASE: PresetConfiguration = PresetConfiguration {
    id: "default",
    // EASA.A.131, pages 5 and 9
    wing_area: Some(m2(18.55)),
    // EASA.A.131, pages 6 and 10
    max_takeoff_mass: Some(kg(850.)),
    vra: Some(kmh(180.)),
    va: Some(kmh(180.)),
    max_aerotow_speed: Some(kmh(160.)),
    max_landing_gear_speed: Some(kmh(180.)),
    ..PresetConfiguration::with_polar(POLAR)
};

/// EASA.A.131, pages 5 and 9. Both variants have the same engine and propeller.
const ENGINE: Option<Engine> = Some(Engine::SelfLaunch(Drive::Petrol));
const FUEL: Option<Fuel> = Some(Fuel {
    // The certificate refers to the flight manual.
    capacity: None,
    // Engine web page
    consumption_per_hour: Some(liters(24.5)),
    arm: None,
});

pub(crate) const FAMILY: Family = Family {
    name: "Eta",
    presets: &[
        Preset {
            id: "eta",
            name: "Eta",
            seats: Some(Seats::Tandem {
                front_arm: None,
                rear_arm: None,
            }),
            engine: ENGINE,
            fuel: FUEL,
            configurations: &[PresetConfiguration {
                weglide_id: Some(373),
                // DMSt, page 1
                dmst_index: Some(127.),
                // OLC
                olc_handicap: Some(126.),
                vne: vne(280.),
                flaps: Some(Flaps::Settings {
                    reference_mass: None,
                    settings: &flaps(280.),
                }),
                center_of_gravity_limits: center_of_gravity_limits(215., 350.),
                ..BASE
            }],
            ..Preset::EMPTY
        },
        // The polar of the Eta is only an approximation for this variant. The NimEta has a
        // slimmer fuselage, and since 2017 new outer wings (Streifeneder web page). Idaflieg
        // measured it in 2021, but the report is not finished (Idaflieg list). The DMSt list
        // and the OLC list rate it one point higher than the Eta.
        Preset {
            id: "nimeta-x",
            name: "NimEta X",
            // The certificate uses "EtaN4" and "nimeta".
            alternative_names: &["NimEta", "EtaN4"],
            seats: Some(Seats::One { arm: None }),
            engine: ENGINE,
            fuel: FUEL,
            configurations: &[PresetConfiguration {
                weglide_id: Some(374),
                // DMSt, page 1
                dmst_index: Some(128.),
                // OLC. The list gives 125 for the NimEta without the X.
                olc_handicap: Some(127.),
                // The flight manual in the BFU bulletin, page 44, gives 280 km/h. It is older
                // than the certificate.
                vne: vne(270.),
                flaps: Some(Flaps::Settings {
                    reference_mass: None,
                    settings: &flaps(270.),
                }),
                center_of_gravity_limits: center_of_gravity_limits(275., 312.),
                ..BASE
            }],
            ..Preset::EMPTY
        },
    ],
};
