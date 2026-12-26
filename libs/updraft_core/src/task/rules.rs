//! The rules of a task.

use super::zone::{RuleSetZones, Zone};
use serde::{Deserialize, Serialize};

/// The rules that the pilot selects for a task.
///
/// A field without a value in the JSON gets its default, so that a task file with an invalid rule keeps
/// its points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TaskRules {
    #[serde(default)]
    pub rule_set: RuleSet,
}

/// Gives the type of a task and the zone of each point.
///
/// All rule sets except [`Self::Aat`] are for a racing task and differ in the zones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum RuleSet {
    /// A racing task in the German contest rules ([SWO 2026]).
    ///
    /// The rules permit a shorter start line and a larger finish cylinder. The task sheet of the
    /// contest has the exact values.
    ///
    /// [SWO 2026]: https://www.daec.de/media/files/2026/Segelflug/Regelwerke/SWO2026.pdf
    #[default]
    Racing,
    /// An assigned area task in the German contest rules, with the same limits as [`Self::Racing`].
    ///
    /// The rules give no size for the areas. The most common radius in contests is 20 km.
    Aat,
    /// A declared task of the DMSt, the German decentralized cross-country contest.
    Dmst,
    /// A declared task for an FAI badge or record (FAI Sporting Code, Section 3).
    Fai,
    /// A race of the FAI Sailplane Grand Prix.
    GrandPrix,
}

impl RuleSet {
    /// Returns the zones of the points that have no zone of their own.
    pub fn zones(self) -> RuleSetZones {
        let (start, turnpoint, finish) = match self {
            Self::Racing => (
                Zone::line(20_000.),
                Zone::DAEC_KEYHOLE,
                Zone::cylinder(5_000.),
            ),
            Self::Aat => (
                Zone::line(20_000.),
                Zone::cylinder(20_000.),
                Zone::cylinder(5_000.),
            ),
            Self::Dmst => (
                Zone::cylinder(1_000.),
                Zone::OPEN_KEYHOLE,
                Zone::cylinder(1_000.),
            ),
            Self::Fai => (Zone::line(1_000.), Zone::OPEN_KEYHOLE, Zone::line(1_000.)),
            Self::GrandPrix => (Zone::line(5_000.), Zone::cylinder(500.), Zone::line(500.)),
        };
        RuleSetZones {
            start,
            turnpoint,
            finish,
        }
    }
}
