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
//! Each configuration has a polar, because Updraft cannot calculate netto,
//! arrival heights, or performance values without it. Leave out a configuration
//! without a polar, and a preset without any configuration. The comment in the
//! module names them and the reason. The [conventions](#polar) say when a
//! configuration can use the polar of another one.
//!
//! The other values can be missing. `None` means that the value is not known. A
//! flight manual can also say that an aircraft does not have a part. Use
//! [`Engine::None`], [`Flaps::None`], or an empty list of water tanks for
//! this case.
//!
//! The empty mass and the arm of the empty aircraft come from the weighing report of
//! each aircraft. A preset has only a [typical empty mass](#typical-empty-mass) and no
//! arm.
//!
//! # Sources
//!
//! Each value needs a source: a flight manual, a type certificate, a document
//! of the manufacturer, or the official DMSt and OLC lists. A comment above
//! the value, or above a group of values from the same page, names the
//! document, the edition, and the page. When a family uses several documents,
//! a list at the top of its module gives each document a short name, and the
//! comments use this name. Leave a value without a source empty. Only the polar
//! cannot be empty. Do not add the documents to the repository.
//!
//! Enter each value in the unit of its source, with the helpers in [`units`].
//!
//! The WeGlide IDs and the alternative names need no comment. The IDs come from
//! WeGlide. The same ID can occur in several presets, because WeGlide does not
//! distinguish all variants.
//!
//! The polar, wing area, maximum takeoff mass, and typical empty mass of many presets
//! come from the previous built-in polar list. The source of this list is unknown.
//! These values have no comment. Replace them when a source is available.
//!
//! ## Conflicts between sources
//!
//! - Use the newest available edition of the manual for the variant. When the
//!   manuals of two variants differ, each preset uses its own manual.
//! - Within one manual, the limitations section has priority over the other
//!   sections. Use the type certificate for a value that the manual does not
//!   give.
//! - Use a value from the manual of another variant only when both variants
//!   have the same part, and say so in the comment.
//! - Mention a conflict in the comment only when a reader can otherwise think
//!   that the value is wrong.
//!
//! ## Different limits within one variant
//!
//! Aircraft of the same variant can have different limits. The preset has one
//! value, and a comment names the other one and the aircraft that have it.
//!
//! - When the manufacturer changed a limit during the production, use the limit
//!   of the newer aircraft.
//! - When a limit depends on an option, for example a modification or removable
//!   winglets, use the lower limit.
//!
//! # Conventions
//!
//! ## Polar
//!
//! Use the coefficients when the manual prints them. Otherwise, take three
//! points from the table or the curve for the mass without water. Good speeds
//! are about 90, 130, and 170 km/h. The calculated curve must be close to the
//! printed curve between these speeds. A quadratic curve cannot follow the
//! steep increase of the sink rate at higher speeds.
//!
//! When the manual gives a wing loading instead of a mass, multiply it by the
//! wing area in the code, for example `kg(33. * 10.5)`.
//!
//! When no source gives a polar, use the polar of another variant with the same
//! wing geometry, and say so in the comment. Do not estimate a polar, and do not
//! use the polar of another span. Only [winglets](#winglets-and-tips) can use the
//! polar of the standard tips.
//!
//! ## Stall speed
//!
//! Use the speed with retracted airbrakes, and with the landing setting of the
//! flaps. When the manual gives several masses, use the one that is closest to
//! the reference mass of the polar. When it gives a range of speeds, use the
//! upper end.
//!
//! - The stall speed increases with the square root of the mass. The printed
//!   speed at a low mass is often too low for the speed at a high mass, because
//!   the airspeed indication oscillates. In this case, use the speed at the high
//!   mass and say so in the comment.
//! - Some manuals give the landing setting only with extended airbrakes. In this
//!   case, use another setting that the manual permits for the landing, and name
//!   it in the comment.
//!
//! ## V<sub>NE</sub> by altitude
//!
//! Some manuals have a table with steps, where one speed is the limit for a range
//! of altitudes. Store each speed with the upper end of its range, and describe
//! the steps in the comment.
//!
//! ## Flaps
//!
//! Flight manuals often recommend a speed range for each setting. The lower end
//! of the range is the switch speed. Use the ranges for the flight without
//! water. Leave the switch speed empty for a setting without a recommended
//! range.
//!
//! ## Water tanks
//!
//! - A left tank and a right tank are one tank with the total capacity. Tanks
//!   that always dump together and have the same arm, or no known arm, are also
//!   one tank.
//! - The names are "Wing" for the main tanks, "Tips" for tanks in removable
//!   tips, and "Tail" for a tail tank that dumps together with the wing. "Trim"
//!   is a tail tank that the pilot cannot dump in flight. With two of them, the
//!   names are "Trim top" and "Trim bottom". Use the same name for the same tank
//!   in all configurations.
//! - [`WaterTank::can_dump_in_flight()`] uses these names. Do not use a name that
//!   starts with "Trim" for a tank that the pilot can dump in flight.
//! - When the manual gives one dump time for all tanks, each tank has this
//!   dump time.
//! - When the manual gives only an upper limit for the dump time of a tail tank,
//!   use this limit and say so in the comment.
//! - When the manual says only that the tail tank dumps faster than the wing tanks, the
//!   upper limit is the dump time of the wing tanks. If the manual also gives a dump rate
//!   for the wing tanks that decreases near the end, the upper limit is their capacity
//!   divided by this rate, rounded to 10 s. This limit has priority over one dump time for
//!   all tanks.
//! - When the arm changes with the amount of water, use the arm of the full
//!   tank.
//!
//! ## Center of gravity
//!
//! Use the printed limits. Some manuals also contain a diagram with a narrower
//! range. Use the corner points of a diagram only when the text has no limits.
//!
//! A caution zone is a part of the permitted range at the aft limit, for example the aft
//! 25 %. Use it only when the manual calls it a caution zone or advises against it. A range
//! that needs water in the fin is not a caution zone.
//!
//! ## Loads
//!
//! - When a part has optional sizes, the preset has the standard size. A
//!   comment names the other sizes.
//! - When the manual gives a range for a mass, use the highest value.
//! - When the arm of the pilot depends on the mass of the pilot, use the printed
//!   arm for the aft limit at the mass that is closest to 85 kg, the planned
//!   default mass of a pilot. Describe the other values in the comment.
//! - When the aircraft has several holders for trim ballast, the preset has the
//!   main holder. A comment names the other ones.
//! - The format intentionally has no maximum mass without water.
//! - Propulsion equipment and other removable equipment contain only items with a
//!   mass in the manual. All items of a preset have different names.
//! - The fuel capacity excludes the unusable fuel. The arm of several fuel tanks
//!   is the mean of the full tanks, weighted by their capacities.
//!
//! ## Typical empty mass
//!
//! - A variant without an own value uses the value of a variant with the same airframe and
//!   the same kind of engine. An engine adds too much mass for a value from a variant
//!   without it.
//! - With several spans, use the value for the heaviest one. The calculated takeoff mass is
//!   then more likely too high than too low.
//! - Leave out a value from the list that is not plausible beside the maximum takeoff mass
//!   or the other variants.
//!
//! ## Winglets and tips
//!
//! Optional winglets are a separate configuration when the DMSt list or WeGlide
//! distinguishes them. When no source gives the polar, the wing area, or the
//! stall speed with winglets, use the values of the standard tips and say so in
//! the comment. A limit needs a source that covers the aircraft with winglets.
//!
//! ## Alternative names
//!
//! [`match_type_name()`] uses these names to find the preset for a type from
//! FlarmNet. Add the names from the type certificate and the common names in
//! FlarmNet. Skip spellings that differ only in case, spaces, or hyphens, and
//! names that only add the span or the winglets to the name of the family.
//!
//! # Examples
//!
//! This fictional preset uses all values of the format. The two
//! configurations share their values through `base()`. It takes the polar as a
//! parameter, because each span has its own polar. Inside such a function, a list
//! that calls the unit helpers needs a `const` block:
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
//! const fn base(polar: Polar) -> PresetConfiguration {
//!     PresetConfiguration {
//!         // Page 2-3
//!         min_approach_speed: Some(kmh(95.)),
//!         vra: Some(kmh(190.)),
//!         va: Some(kmh(200.)),
//!         max_winch_launch_speed: Some(kmh(140.)),
//!         max_aerotow_speed: Some(kmh(180.)),
//!         max_landing_gear_speed: Some(kmh(190.)),
//!         max_airbrake_speed: Some(kmh(280.)),
//!         // Page 5-4
//!         vne: Some(Vne {
//!             speed: kmh(280.),
//!             constant_up_to: Some(meters(3000.)),
//!             table: const { &[(meters(4000.), kmh(266.)), (meters(5000.), kmh(252.))] },
//!         }),
//!         // Page 4-12
//!         flaps: Some(Flaps::Settings {
//!             reference_mass: Some(kg(450.)),
//!             settings: const { &[
//!                 FlapSetting { name: "1", switch_speed: Some(kmh(150.)), max_speed: Some(kmh(280.)) },
//!                 FlapSetting { name: "2", switch_speed: Some(kmh(100.)), max_speed: Some(kmh(200.)) },
//!                 FlapSetting { name: "L", switch_speed: None, max_speed: Some(kmh(140.)) },
//!             ] },
//!         }),
//!         // Page 2-6
//!         center_of_gravity_limits: Some(CenterOfGravityLimits::ByMass(const { &[
//!             (kg(400.), CenterOfGravityRange { forward: mm(250.), aft: mm(400.) }),
//!             (kg(550.), CenterOfGravityRange { forward: mm(280.), aft: mm(380.) }),
//!         ] })),
//!         center_of_gravity_caution_share: Some(0.25),
//!         // Page 7-9
//!         water_tanks: Some(const { &[
//!             WaterTank {
//!                 name: "Wing",
//!                 capacity: liters(160.),
//!                 dump_time: Some(seconds(240)),
//!                 arm: Some(mm(200.)),
//!             },
//!             WaterTank {
//!                 name: "Tail",
//!                 capacity: liters(5.),
//!                 dump_time: None,
//!                 arm: Some(mm(4100.)),
//!             },
//!         ] }),
//!         ..PresetConfiguration::with_polar(polar)
//!     }
//! }
//!
//! const FAMILY: Family = Family {
//!     name: "Example",
//!     presets: &[Preset {
//!         id: "example-1t",
//!         name: "Example 1T",
//!         alternative_names: &["EX1T"],
//!         // Page 6-8
//!         typical_empty_mass: Some(kg(270.)),
//!         seats: Some(Seats::One { arm: Some(mm(-500.)) }),
//!         baggage_arm: Some(mm(150.)),
//!         propulsion_equipment: &[],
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
//!                 // Page 1-5
//!                 wing_area: Some(m2(10.)),
//!                 max_takeoff_mass: Some(kg(525.)),
//!                 // Page 5-2
//!                 stall_speed: Some(StallSpeed { speed: kmh(75.), mass: Some(kg(400.)) }),
//!                 // DMSt index list 2026, page 3
//!                 dmst_index: Some(112.),
//!                 // OLC handicap list 2026, page 2
//!                 olc_handicap: Some(110.),
//!                 // Page 5-8
//!                 ..base(Polar::from_points(
//!                     [(kmh(90.), mps(0.6)), (kmh(130.), mps(0.9)), (kmh(180.), mps(2.))],
//!                     kg(350.),
//!                 ))
//!             },
//!             PresetConfiguration {
//!                 id: "18m",
//!                 name: Some("18 m"),
//!                 // Page 1-5
//!                 wing_area: Some(m2(11.)),
//!                 max_takeoff_mass: Some(kg(550.)),
//!                 // Page 5-9
//!                 ..base(Polar::from_points(
//!                     [(kmh(90.), mps(0.5)), (kmh(130.), mps(0.8)), (kmh(180.), mps(2.))],
//!                     kg(360.),
//!                 ))
//!             },
//!         ],
//!     }],
//! };
//! # assert_eq!(FAMILY.presets[0].configurations.len(), 2);
//! ```

mod configuration;
mod families;
mod preset;
mod type_name;
pub mod units;

pub use configuration::{
    CenterOfGravityLimits, CenterOfGravityRange, FlapSetting, Flaps, Polar, PresetConfiguration,
    StallSpeed, Vne, WaterTank,
};
pub use families::FAMILIES;
pub use preset::{Drive, Engine, Equipment, Family, Fuel, Preset, Seats, TrimBallast};
pub use type_name::{TypeNameMatch, match_type_name};
