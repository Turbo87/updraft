use crate::flat_map::{Point, is_clear_of_circle};
use updraft_geo::LatLon;
use updraft_units::{Angle, Length};

/// A zone that is a line, which the glider must cross in one direction.
///
/// # Examples
///
/// ```
/// use updraft_geo::LatLon;
/// use updraft_obs_zone::LineZone;
/// use updraft_units::{Angle, Length};
///
/// // A line of 20 km from west to east, which the glider crosses to the north
/// let line = LineZone {
///     center: LatLon::from_degrees(50., 7.),
///     direction: Angle::ZERO,
///     half_length: Length::from_kilometers(10.),
/// };
/// let south = LatLon::from_degrees(49.999, 7.05);
/// let north = LatLon::from_degrees(50.001, 7.05);
/// assert!(line.crossing(south, north).is_some());
/// assert!(line.crossing(north, south).is_none());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineZone {
    pub center: LatLon,
    /// The true direction of a forward crossing at the center. The line is at a right angle to it.
    pub direction: Angle,
    /// The distance from the center to each end of the line.
    pub half_length: Length,
}

impl LineZone {
    /// Returns where the straight track between two positions crosses the line in the forward
    /// direction, as a fraction of the way from the first position (0) to the second one (1).
    ///
    /// A position on the line is in front of it. A track that ends on the line thus crosses it, and the
    /// next track does not cross it again.
    ///
    /// A line with the opposite [`Self::direction`] finds the crossings in the other direction.
    pub fn crossing(&self, from: LatLon, to: LatLon) -> Option<f64> {
        if is_clear_of_circle(self.center, self.half_length, from, to) {
            return None;
        }
        let [from, to] = [from, to].map(|p| Point::new(self.center, self.direction, p));
        if from.y >= 0. || to.y < 0. {
            return None;
        }
        let fraction = from.y / (from.y - to.y);
        let along = from.x + (to.x - from.x) * fraction;
        (along.abs() <= self.half_length.as_meters()).then_some(fraction)
    }
}
