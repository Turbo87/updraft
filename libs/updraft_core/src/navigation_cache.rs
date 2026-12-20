use std::cell::Cell;
use updraft_geo::LatLon;
use updraft_units::{Angle, Length};

/// A distance and an initial bearing.
type Course = (Length, Angle);

/// Keeps the last course between two positions.
///
/// The core calculates the navigation at each tick, but the ownship position changes only with a
/// fix. The geodesic is the slowest part of this calculation. Each target needs its own cache,
/// because another target replaces the course.
#[derive(Debug, Default)]
pub struct NavigationCache(Cell<Option<((LatLon, LatLon), Course)>>);

impl NavigationCache {
    /// Returns the same result as [`LatLon::distance_bearing()`].
    pub fn distance_bearing(&self, from: LatLon, to: LatLon) -> Course {
        if let Some((positions, course)) = self.0.get()
            && positions == (from, to)
        {
            return course;
        }
        let course = from.distance_bearing(to);
        self.0.set(Some(((from, to), course)));
        course
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn course_follows_each_change_of_a_position() {
        let [a, b, c] = [6., 7., 8.].map(|longitude| LatLon::from_degrees(50., longitude));
        let cache = NavigationCache::default();
        for (from, to) in [(a, b), (a, b), (a, c), (b, c), (c, b), (a, b)] {
            assert_eq!(cache.distance_bearing(from, to), from.distance_bearing(to));
        }
    }
}
