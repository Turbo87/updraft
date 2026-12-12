//! Built-in aircraft presets for Updraft.
//!
//! An aircraft preset supplies the known values of an aircraft type, so that
//! a pilot enters only the values that differ. The presets are constant data.
//! Each family of aircraft has its own module, and [`FAMILIES`] lists all of
//! them.
//!
//! # Families, presets, and configurations
//!
//! - A [`Family`] groups the variants that pilots know under one name, for
//!   example Discus 2. Ventus 2 and Ventus 3 are separate families. The
//!   families do not follow the type certificates.
//! - A [`Preset`] is one variant of an airframe. Another fuselage or another
//!   engine makes another preset. Discus 2a, 2b, and 2c are separate presets,
//!   and so are the turbo, FES, and jet variants of a type.
//! - A [`PresetConfiguration`] is one state of the wing of a preset.
//!   Everything that a pilot can swap at the wing is a configuration, for
//!   example 15 m tips, 18 m tips, and neo winglets.
//!
//! # IDs
//!
//! Each preset and each preset configuration has a permanent ID. Stored
//! aircraft refer to these IDs. Do not change or remove an ID, also when the
//! name of the preset changes.
//!
//! An ID contains lowercase letters, digits, and hyphens. The ID of a preset
//! is unique across all families. The ID of a configuration is unique only
//! within its preset, so a full reference contains both IDs. This
//! documentation writes it as `ls-8/18m`. The ID of a configuration without a
//! name is `default`. It also stays `default` when the configuration gets a
//! name later.
//!
//! # Missing values
//!
//! A preset can be incomplete. `None` means that the value is not known. A
//! flight manual can also say that an aircraft does not have a part. Use
//! [`Engine::None`], [`Flaps::None`], or an empty list of water tanks for
//! this case.
//!
//! A preset has no empty mass and no arm of the empty aircraft, because these
//! values come from the weighing report of each aircraft.
//!
//! # Sources
//!
//! Each value needs a source: a flight manual, a type certificate, a document
//! of the manufacturer, or the official DMSt and OLC lists. A comment above
//! the value, or above a group of values from the same page, names the
//! document, the edition, and the page. Leave a value without a source empty.
//! Do not add the documents to the repository.
//!
//! Enter each value in the unit of its source, with the helpers in [`units`].
//!
//! The polar, wing area, and maximum takeoff mass of many presets come from
//! the previous built-in polar list. The source of this list is unknown.
//! These values have no comment. Replace them when a source is available.
//!
//! # Examples
//!
//! This fictional preset uses all values of the format. The two
//! configurations share their values through `BASE`:
//!
//! ```
//! use updraft_aircraft_presets::units::*;
//! use updraft_aircraft_presets::{
//!     CenterOfGravityLimits, CenterOfGravityRange, Drive, Engine, Equipment, Family, FlapSetting,
//!     Flaps, Fuel, Polar, Preset, PresetConfiguration, Seats, StallSpeed, TrimBallast, Vne,
//!     WaterTank,
//! };
//!
//! // Flight manual Example 1T, edition May 2020
//!
//! const BASE: PresetConfiguration = PresetConfiguration {
//!     // Page 2-3
//!     min_approach_speed: Some(kmh(95.)),
//!     vra: Some(kmh(190.)),
//!     va: Some(kmh(200.)),
//!     max_winch_launch_speed: Some(kmh(140.)),
//!     max_aerotow_speed: Some(kmh(180.)),
//!     max_landing_gear_speed: Some(kmh(190.)),
//!     max_airbrake_speed: Some(kmh(280.)),
//!     // Page 5-4
//!     vne: Some(Vne {
//!         speed: kmh(280.),
//!         constant_up_to: Some(meters(3000.)),
//!         table: &[(meters(4000.), kmh(266.)), (meters(5000.), kmh(252.))],
//!     }),
//!     // Page 4-12
//!     flaps: Some(Flaps::Settings {
//!         reference_mass: Some(kg(450.)),
//!         settings: &[
//!             FlapSetting { name: "1", switch_speed: Some(kmh(150.)), max_speed: Some(kmh(280.)) },
//!             FlapSetting { name: "2", switch_speed: Some(kmh(100.)), max_speed: Some(kmh(200.)) },
//!             FlapSetting { name: "L", switch_speed: None, max_speed: Some(kmh(140.)) },
//!         ],
//!     }),
//!     // Page 2-6
//!     center_of_gravity_limits: Some(CenterOfGravityLimits::ByMass(&[
//!         (kg(400.), CenterOfGravityRange { forward: mm(250.), aft: mm(400.) }),
//!         (kg(550.), CenterOfGravityRange { forward: mm(280.), aft: mm(380.) }),
//!     ])),
//!     // Page 7-9
//!     water_tanks: Some(&[
//!         WaterTank {
//!             name: "Wing",
//!             capacity: liters(160.),
//!             dump_time: Some(seconds(240)),
//!             arm: Some(mm(200.)),
//!         },
//!         WaterTank {
//!             name: "Tail",
//!             capacity: liters(5.),
//!             dump_time: None,
//!             arm: Some(mm(4100.)),
//!         },
//!     ]),
//!     ..PresetConfiguration::EMPTY
//! };
//!
//! const FAMILY: Family = Family {
//!     name: "Example",
//!     presets: &[Preset {
//!         id: "example-1t",
//!         name: "Example 1T",
//!         alternative_names: &["EX1T"],
//!         // Page 6-8
//!         seats: Some(Seats::One { arm: Some(mm(-500.)) }),
//!         baggage_arm: Some(mm(150.)),
//!         removable_equipment: &[Equipment {
//!             name: "Fin battery",
//!             mass: kg(4.5),
//!             arm: Some(mm(4000.)),
//!         }],
//!         trim_ballast: Some(TrimBallast {
//!             name: "Nose",
//!             max_mass: kg(10.),
//!             piece_mass: Some(kg(2.5)),
//!             arm: Some(mm(-1700.)),
//!         }),
//!         // Page 2-4
//!         engine: Some(Engine::Sustainer(Drive::Petrol)),
//!         fuel: Some(Fuel {
//!             capacity: Some(liters(13.)),
//!             consumption_per_hour: Some(liters(14.)),
//!             arm: Some(mm(700.)),
//!         }),
//!         configurations: &[
//!             PresetConfiguration {
//!                 id: "15m",
//!                 name: Some("15 m"),
//!                 weglide_id: Some(1),
//!                 // Page 5-8
//!                 polar: Some(Polar::from_points(
//!                     [(kmh(90.), mps(0.6)), (kmh(130.), mps(0.9)), (kmh(180.), mps(2.))],
//!                     kg(350.),
//!                 )),
//!                 // Page 1-5
//!                 wing_area: Some(m2(10.)),
//!                 max_takeoff_mass: Some(kg(525.)),
//!                 // Page 5-2
//!                 stall_speed: Some(StallSpeed { speed: kmh(75.), mass: Some(kg(400.)) }),
//!                 // DMSt index list 2026, page 3
//!                 dmst_index: Some(112.),
//!                 // OLC handicap list 2026, page 2
//!                 olc_handicap: Some(110.),
//!                 ..BASE
//!             },
//!             PresetConfiguration {
//!                 id: "18m",
//!                 name: Some("18 m"),
//!                 // Page 1-5
//!                 wing_area: Some(m2(11.)),
//!                 max_takeoff_mass: Some(kg(550.)),
//!                 ..BASE
//!             },
//!         ],
//!     }],
//! };
//! # assert_eq!(FAMILY.presets[0].configurations.len(), 2);
//! ```

mod configuration;
mod families;
mod preset;
pub mod units;

pub use configuration::{
    CenterOfGravityLimits, CenterOfGravityRange, FlapSetting, Flaps, Polar, PresetConfiguration,
    StallSpeed, Vne, WaterTank,
};
pub use families::FAMILIES;
pub use preset::{Drive, Engine, Equipment, Family, Fuel, Preset, Seats, TrimBallast};
