//! Short constructors for the units that flight manuals use.

use std::time::Duration;
use updraft_units::{Area, Length, Mass, PressureAltitude, Speed, Volume};

/// A mass in kilograms.
pub const fn kg(value: f64) -> Mass {
    Mass::from_kilograms(value)
}

/// A mass in pounds.
pub const fn lb(value: f64) -> Mass {
    Mass::from_pounds(value)
}

/// An area in square meters.
pub const fn m2(value: f64) -> Area {
    Area::from_square_meters(value)
}

/// A speed in kilometers per hour.
pub const fn kmh(value: f64) -> Speed {
    Speed::from_kilometers_per_hour(value)
}

/// A speed in knots.
pub const fn kt(value: f64) -> Speed {
    Speed::from_knots(value)
}

/// A speed in meters per second.
pub const fn mps(value: f64) -> Speed {
    Speed::from_meters_per_second(value)
}

/// An arm in millimeters.
pub const fn mm(value: f64) -> Length {
    Length::from_meters(value / 1000.)
}

/// A volume in liters.
pub const fn liters(value: f64) -> Volume {
    Volume::from_liters(value)
}

/// An altitude in meters.
pub const fn meters(value: f64) -> PressureAltitude {
    PressureAltitude::new(Length::from_meters(value))
}

/// An altitude in feet.
pub const fn feet(value: f64) -> PressureAltitude {
    PressureAltitude::new(Length::from_feet(value))
}

/// A duration in seconds.
pub const fn seconds(value: u64) -> Duration {
    Duration::from_secs(value)
}
