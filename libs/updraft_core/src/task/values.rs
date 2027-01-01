use super::TaskTime;
use crate::LatLon;
use crate::navigation::{Navigation, NavigationArrival};
use serde::Serialize;
use std::time::Duration;
use updraft_units::Length;

/// The values of the open task for the task panel, and its route in flight for the map.
///
/// They have a topic of their own, because the shell saves files after each change of
/// [`Topic::Task`](crate::Topic::Task), and these values change with each position.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TaskValues {
    /// The places of the route in flight of an AAT, one for each task point. The list is empty in a racing task, whose
    /// route goes through the centers of the points.
    ///
    /// The route begins where [`Self::distance_meters`] begins after the finish, and ends at the center of the finish. In
    /// each area before the next point, it goes through the place that counts for the task distance. These places
    /// together give the longest way to the target of the next area. From the next area on, it goes through the targets,
    /// also in a reached area. While the start is the next point, an earlier attempt has no effect.
    ///
    /// After the finish, the route goes through all places that count for [`Self::distance_meters`].
    pub route: Vec<LatLon>,
    /// The IDs of the points whose place in [`Self::route`] is a [manual target](super::Task::manual_targets). A target
    /// outside of its area does not count, because the automatic one takes its place.
    pub manual_targets: Vec<u32>,
    /// The task distance in meters: the sum of the legs between the centers of the points. The last leg can
    /// end at the edge of the finish, see [`Zone::distance_to_edge`](super::Zone::distance_to_edge).
    ///
    /// In an AAT, the legs go through the targets of the areas while the start is the next point. After the finish, they
    /// go through the places that count for a scorer: one place in each reached area, which together give the longest
    /// distance. An area that the glider did not reach counts with the best place in it, or with the place at which the
    /// glider was closest to it. The first leg then begins at the center of a start line, and also without a start. For
    /// another start zone, it begins at the place of the start.
    ///
    /// `None` with fewer than two points, and in an AAT between the start and the finish.
    pub distance_meters: Option<f64>,
    /// `None` without a position or without a next point.
    pub remaining_distance: Option<RemainingDistance>,
    /// The arrival height after a glide from the present altitude over the center of the next point and of each
    /// later one, or over the target of an area. It includes neither the terrain nor the height at a turnpoint.
    ///
    /// With a [minimum finish height](super::TaskRules::minimum_finish_height_meters), it is the height above this
    /// value at the place where [`Self::distance_meters`] ends. Without one, it is the height at the center of the
    /// finish above its elevation and the arrival reserve, also when the distances end at the edge.
    ///
    /// `None` without a remaining distance, without the altitude or the polar, and when the wind prevents the
    /// glide on a leg. Without a minimum finish height, it is also `None` without the elevation of the finish.
    pub arrival: Option<NavigationArrival>,
    /// `None` without a position or an altitude, without a polar, with a MacCready setting of 0, and while the
    /// elevation of the finish is not known and the task has no
    /// [minimum finish height](super::TaskRules::minimum_finish_height_meters). It is also `None` when the wind is too
    /// strong for a leg, and when the finish is 24 hours or more away.
    ///
    /// On the ground, it is `None` unless the start is the next point. After the finish, it is always `None`.
    pub predicted_finish: Option<PredictedFinish>,
    /// The time of the last start, or `None` without one.
    ///
    /// While the start is the next point, the pilot did not accept this start yet, unless it is from an
    /// earlier attempt. A selection of another point accepts it, also when the app does not ask about it.
    pub last_start: Option<TaskTime>,
    /// By how much the glider was above the
    /// [maximum height](super::TaskRules::maximum_start_height_meters) at [`Self::last_start`], in meters.
    ///
    /// The altitude at the start comes from the MSL altitudes of the two fixes around it, by its time between them.
    /// `None` when the glider was not too high, without a last start or a maximum height, and when one of the two
    /// fixes has no fresh altitude.
    pub above_maximum_start_height_meters: Option<f64>,
    /// By how much the glider was above the
    /// [maximum ground speed](super::TaskRules::maximum_start_speed_meters_per_second) at [`Self::last_start`].
    ///
    /// The speed at the start is the length of the track from 8 seconds before to 8 seconds after it, divided by
    /// this time ([SWO 2026], section 7.3.4). The track goes in straight lines from fix to fix.
    ///
    /// `None` when the glider was not too fast, without a last start or a maximum speed, and in the first 8 seconds
    /// after the start. It is also `None` when the recording began less than 8 seconds before the start, and with a
    /// position jump in this time.
    ///
    /// [SWO 2026]: https://www.daec.de/media/files/2026/Segelflug/Regelwerke/SWO2026.pdf
    pub above_maximum_start_speed_meters_per_second: Option<f64>,
    /// By how much the glider was below the
    /// [minimum finish height](super::TaskRules::minimum_finish_height_meters) at the finish, in meters.
    ///
    /// The altitude at the finish comes from the MSL altitudes of the two fixes around it, by its time between them.
    /// `None` when the glider was not too low, without a reached finish or a minimum finish height, and
    /// when one of the two fixes has no fresh altitude.
    pub below_minimum_finish_height_meters: Option<f64>,
    /// `None` while the start is the next point, without a start, and without a position. After the finish, no
    /// position is necessary.
    pub timing: Option<TaskTiming>,
}

/// The distance from the glider to the center of the next point, and from there along the legs to the finish. In an AAT,
/// it goes through the target of each area.
///
/// It ends at the same place as [`TaskValues::distance_meters`]. When this is the edge of the finish and the
/// finish is the next point, the distance is 0 inside of it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RemainingDistance {
    pub meters: f64,
    /// Whether the position of the glider is stale.
    pub stale: bool,
}

/// The time at which the glider probably finishes the task.
///
/// The prediction is the one of the time plan of an AAT: the MacCready theory with the polar, the last known wind, and the
/// present height above the height that [`TaskValues::arrival`] counts from. The way is that of
/// [`TaskValues::remaining_distance`].
///
/// While the start is the next point, the prediction is for a start now. The way is then that of
/// [`TaskValues::distance_meters`], and the height counts only in flight.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PredictedFinish {
    pub time: TaskTime,
    /// The time from the start to the predicted finish, rounded to full seconds. `None` on the task without a start.
    pub duration_seconds: Option<u32>,
    /// Whether the position of the glider is stale. The prediction then stays as it was at the last fix.
    pub stale: bool,
}

/// The time since the start and the speeds. After the finish, the time and the task speed are those of the complete
/// task.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TaskTiming {
    /// The full seconds from the start to the last recorded fix, or to the finish.
    ///
    /// Both times lose their milliseconds first, as in the app. The pilot can thus calculate this value from
    /// the times that the app shows.
    pub elapsed_seconds: u32,
    /// The covered distance divided by the time since the start. After the finish, it is
    /// [`TaskValues::distance_meters`] divided by the duration.
    ///
    /// The covered distance is the way from the start to the finish minus [`TaskValues::remaining_distance`],
    /// but not below 0. It counts from the center of a start line and of the start of a DMSt task, as the
    /// scoring does. For another start zone, it counts from the place at which the glider left the zone.
    ///
    /// In an AAT, the covered distance is instead the way from the start to a place in a reached area, plus the part of
    /// the way to the next area that the glider covered. This part is the distance from the place to the nearest place
    /// of the next area, minus the distance from the glider to this nearest place, but not below 0. After the last
    /// area, the center of the finish takes the role of the nearest place. The places that give the longest distance
    /// count. A skipped area counts with the best place in it, or with the place at which the glider was closest to it.
    ///
    /// After the finish, the duration of an AAT counts at least the
    /// [minimum time](super::TaskRules::minimum_minutes), as in the scoring.
    ///
    /// In the first 5 minutes, the speed is `None` while it is above V<sub>NE</sub> of the active aircraft. A DMSt
    /// task gives such speeds, because the way from the center of the start to the edge of its zone counts as covered
    /// at the moment of the start.
    pub speed_meters_per_second: Option<f64>,
    /// The speed of the last 60 minutes.
    ///
    /// In a racing task, this is the part of the way to the finish that the glider covered in this time, divided by 60
    /// minutes. It is negative when the glider is farther from the finish than before. A reached point counts with its
    /// center. A skipped point counts with the place at which the glider was closest to it, in the order of the points.
    /// The legs to and from its center thus do not count, unlike in [`Self::speed_meters_per_second`].
    ///
    /// In an AAT, this is the growth of the covered distance of [`Self::speed_meters_per_second`] in this time, divided
    /// by 60 minutes. It is negative when the covered distance became shorter. The earlier distance uses the last fix
    /// that is not later than 60 minutes ago, and the present selections of the pilot. A late selection thus gives the
    /// same speed as an early one.
    ///
    /// `None` in the first 60 minutes and after the finish.
    pub last_hour_speed_meters_per_second: Option<f64>,
    /// Whether the position of the glider is stale. Always `false` after the finish.
    pub stale: bool,
}

impl TaskTiming {
    /// Returns the values from `start` to `end` for a `covered` distance, which is `None` when no speed is known. The
    /// speed is this distance divided by the time, or by `minimum_time` when the time is shorter.
    pub(super) fn new(
        start: TaskTime,
        end: TaskTime,
        covered: Option<Length>,
        minimum_time: Duration,
        stale: bool,
    ) -> Self {
        let [from, to] = [start, end].map(|time| time.unix_milliseconds);
        let full_seconds = to.div_euclid(1000) - from.div_euclid(1000);
        let seconds = ((to - from) as f64 / 1000.).max(minimum_time.as_secs_f64());
        let covered = covered.filter(|_| seconds > 0.);
        Self {
            elapsed_seconds: u32::try_from(full_seconds).unwrap_or_default(),
            speed_meters_per_second: covered.map(|covered| covered.as_meters() / seconds),
            last_hour_speed_meters_per_second: None,
            stale,
        }
    }
}

/// The values that [`Topic::TaskValues`](crate::Topic::TaskValues) and [`Topic::Navigation`](crate::Topic::Navigation)
/// would have with the target of an area at another place.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TargetPreview {
    pub task_values: TaskValues,
    pub navigation: Option<Navigation>,
}
