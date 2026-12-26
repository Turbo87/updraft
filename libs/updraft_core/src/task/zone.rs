//! The observation zones of task points.

use serde::Serialize;

/// The area at a task point that the glider must reach or cross.
///
/// The zones have no effect on the [`TaskProgress`](crate::TaskProgress) yet. A point counts within
/// 500 m.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Zone {
    Cylinder {
        radius_meters: f64,
    },
    /// A line with the point in its middle, at a right angle to the leg.
    Line {
        /// The complete length, with one half on each side of the point.
        length_meters: f64,
    },
    /// A sector that points away from both legs, together with a cylinder around the point.
    Sector {
        /// The outer radius, or `None` for a sector without an outer limit.
        radius_meters: Option<f64>,
        /// The complete angle between the two sides.
        angle_degrees: f64,
        /// The radius of the cylinder.
        inner_radius_meters: f64,
    },
}

/// The zones that a rule set gives to the points of a task.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuleSetZones {
    pub start: Zone,
    pub turnpoint: Zone,
    pub finish: Zone,
}

impl RuleSetZones {
    /// The zones of a racing task in the German contest rules ([SWO 2026]).
    ///
    /// The rules permit a shorter start line and a larger finish cylinder. The task sheet of the
    /// contest has the exact values.
    ///
    /// [SWO 2026]: https://www.daec.de/media/files/2026/Segelflug/Regelwerke/SWO2026.pdf
    pub const RACING: Self = Self {
        start: Zone::Line {
            length_meters: 20_000.,
        },
        turnpoint: Zone::Sector {
            radius_meters: Some(10_000.),
            angle_degrees: 90.,
            inner_radius_meters: 500.,
        },
        finish: Zone::Cylinder {
            radius_meters: 5_000.,
        },
    };
}

impl Default for RuleSetZones {
    fn default() -> Self {
        Self::RACING
    }
}
