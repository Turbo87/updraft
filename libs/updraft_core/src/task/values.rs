use super::TaskTime;
use serde::Serialize;

/// The values of the open task that the task panel shows.
///
/// They have a topic of their own, because the shell saves files after each change of
/// [`Topic::Task`](crate::Topic::Task), and these values change with each position.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TaskValues {
    /// The task distance in meters: the sum of the legs between the centers of the points. The last leg can
    /// end at the edge of the finish, see [`Zone::distance_to_edge`](super::Zone::distance_to_edge).
    ///
    /// `None` with fewer than two points, and for an AAT, because its distance depends on the places that
    /// the glider reaches in the areas.
    pub distance_meters: Option<f64>,
    /// `None` without a position, without a next point, and for an AAT.
    pub remaining_distance: Option<RemainingDistance>,
    /// The time of the last start, or `None` without one.
    ///
    /// While the start is the next point, the pilot did not accept this start yet, unless it is from an
    /// earlier attempt. A selection of another point accepts it, also when the app does not ask about it.
    pub last_start: Option<TaskTime>,
}

/// The distance from the glider to the center of the next point, and from there along the legs to the finish.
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
