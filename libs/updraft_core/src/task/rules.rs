//! The rules of a task.

use super::zone::{RuleSetZones, Zone};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use std::time::Duration;
use updraft_units::{Length, MslAltitude, Speed};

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
    /// Only an [assigned area task](RuleSet::Aat) uses this value. Another rule set keeps it, so that the
    /// pilot can change the rule set and go back.
    #[serde(default)]
    pub minimum_minutes: MinimumMinutes,
    /// The highest altitude above MSL that the contest permits at the start, or `None` without a limit. A start
    /// above it still counts.
    ///
    /// Each contest day can have other limits for the start and the finish, so a new task does not get those of the
    /// task before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub maximum_start_height_meters: Option<HeightLimit>,
    /// The highest ground speed that the contest permits at the start, or `None` without a limit. A faster start
    /// still counts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub maximum_start_speed_meters_per_second: Option<SpeedLimit>,
    /// The lowest altitude above MSL that the contest wants at the finish, or `None` without a limit. A lower
    /// glider still reaches the finish.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub minimum_finish_height_meters: Option<HeightLimit>,
}

impl TaskRules {
    /// Returns the minimum time of an assigned area task, and 0 for each other rule set.
    pub fn minimum_time(&self) -> Duration {
        match self.rule_set {
            RuleSet::Aat => Duration::from_secs(u64::from(self.minimum_minutes.0) * 60),
            _ => Duration::ZERO,
        }
    }
}

/// The minimum time of an assigned area task in minutes.
///
/// Deserialization fails for less than 15 minutes and for more than 12 hours. The contest rules have no
/// limits, but no contest uses such times.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct MinimumMinutes(u16);

impl Default for MinimumMinutes {
    fn default() -> Self {
        Self(180)
    }
}

impl<'de> Deserialize<'de> for MinimumMinutes {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let minutes = u16::deserialize(deserializer)?;
        if !(15..=720).contains(&minutes) {
            return Err(D::Error::custom(
                "The minimum time must be from 15 to 720 minutes",
            ));
        }
        Ok(Self(minutes))
    }
}

/// A height limit from the task sheet of a contest, in meters above MSL.
///
/// Deserialization fails for a value below 0 m and above 5000 m. This finds typing errors, because no contest
/// has such a limit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct HeightLimit(f64);

// The limits exclude NaN, so equality is reflexive.
impl Eq for HeightLimit {}

impl HeightLimit {
    pub fn altitude(self) -> MslAltitude {
        MslAltitude::new(Length::from_meters(self.0))
    }
}

impl<'de> Deserialize<'de> for HeightLimit {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let meters = f64::deserialize(deserializer)?;
        if !(0. ..=5000.).contains(&meters) {
            return Err(D::Error::custom("A height limit must be from 0 to 5000 m"));
        }
        Ok(Self(meters))
    }
}

/// A ground speed limit from the task sheet of a contest, in meters per second.
///
/// Deserialization fails for a value below 0 m/s and above 100 m/s. This finds typing errors, because no contest
/// has such a limit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct SpeedLimit(f64);

// The limits exclude NaN, so equality is reflexive.
impl Eq for SpeedLimit {}

impl SpeedLimit {
    pub fn speed(self) -> Speed {
        Speed::from_meters_per_second(self.0)
    }
}

impl<'de> Deserialize<'de> for SpeedLimit {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let meters_per_second = f64::deserialize(deserializer)?;
        if !(0. ..=100.).contains(&meters_per_second) {
            return Err(D::Error::custom("A speed limit must be from 0 to 100 m/s"));
        }
        Ok(Self(meters_per_second))
    }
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
            Self::Racing => (Zone::line(20_000.), Zone::DAEC_KEYHOLE, Zone::DAEC_FINISH),
            Self::Aat => (
                Zone::line(20_000.),
                Zone::cylinder(20_000.),
                Zone::DAEC_FINISH,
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

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};
    use serde_json::json;

    #[test]
    fn the_minimum_time_has_limits() {
        let load = serde_json::from_value::<MinimumMinutes>;
        for minutes in [15, 100, 720] {
            let loaded = assert_ok!(load(json!(minutes)));
            assert_eq!(assert_ok!(serde_json::to_value(loaded)), json!(minutes));
        }
        for invalid in [json!(14), json!(721), json!(-60), json!(90.5), json!("180")] {
            assert_err!(load(invalid));
        }
    }

    #[test]
    fn a_height_limit_is_from_0_to_5000_meters() {
        let load = serde_json::from_value::<HeightLimit>;
        for meters in [0., 548.64, 5000.] {
            let height = assert_ok!(load(json!(meters)));
            assert_eq!(height.altitude().into_inner().as_meters(), meters);
            assert_eq!(assert_ok!(serde_json::to_value(height)), json!(meters));
        }
        for invalid in [json!(-1), json!(5001), json!("550")] {
            assert_err!(load(invalid));
        }
    }

    #[test]
    fn a_speed_limit_is_from_0_to_100_meters_per_second() {
        let load = serde_json::from_value::<SpeedLimit>;
        for meters_per_second in [0., 47.25, 100.] {
            let limit = assert_ok!(load(json!(meters_per_second)));
            assert_eq!(limit.speed().as_meters_per_second(), meters_per_second);
            let saved = assert_ok!(serde_json::to_value(limit));
            assert_eq!(saved, json!(meters_per_second));
        }
        for invalid in [json!(-1), json!(100.1), json!("47")] {
            assert_err!(load(invalid));
        }
    }
}
