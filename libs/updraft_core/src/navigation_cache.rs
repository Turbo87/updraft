use std::cell::Cell;
use updraft_geo::LatLon;
use updraft_polar::{GlidePolar, GlideSolution};
use updraft_units::{Angle, Length, Speed};

/// A distance and an initial bearing.
type Course = (Length, Angle);

/// The polar and the arguments of [`GlidePolar::solve_glide()`].
type GlideQuery = (GlidePolar, Length, Length, Speed, Speed, Speed);

/// Keeps the last course between two positions and the last glide to the target.
///
/// The core calculates the navigation at each tick, but the ownship position and the glide inputs
/// change only with new data. The geodesic and the glide solution are the slowest parts of this
/// calculation. Each target needs its own cache, because another target replaces the course and
/// the glide.
#[derive(Debug, Default)]
pub struct NavigationCache {
    course: Cell<Option<((LatLon, LatLon), Course)>>,
    glide: Cell<Option<(GlideQuery, Option<GlideSolution>)>>,
}

impl NavigationCache {
    /// Returns the same result as [`LatLon::distance_bearing()`].
    pub fn distance_bearing(&self, from: LatLon, to: LatLon) -> Course {
        if let Some((positions, course)) = self.course.get()
            && positions == (from, to)
        {
            return course;
        }
        let course = from.distance_bearing(to);
        self.course.set(Some(((from, to), course)));
        course
    }

    /// Returns the same result as [`GlidePolar::solve_glide()`].
    pub fn solve_glide(
        &self,
        polar: &GlidePolar,
        distance: Length,
        altitude: Length,
        mac_cready: Speed,
        tailwind: Speed,
        crosswind: Speed,
    ) -> Option<GlideSolution> {
        let query = (*polar, distance, altitude, mac_cready, tailwind, crosswind);
        if let Some((cached, solution)) = self.glide.get()
            && cached == query
        {
            return solution;
        }
        let solution = polar.solve_glide(distance, altitude, mac_cready, tailwind, crosswind);
        self.glide.set(Some((query, solution)));
        solution
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use updraft_units::Mass;

    #[test]
    fn course_follows_each_change_of_a_position() {
        let [a, b, c] = [6., 7., 8.].map(|longitude| LatLon::from_degrees(50., longitude));
        let cache = NavigationCache::default();
        for (from, to) in [(a, b), (a, b), (a, c), (b, c), (c, b), (a, b)] {
            assert_eq!(cache.distance_bearing(from, to), from.distance_bearing(to));
        }
    }

    #[test]
    fn glide_follows_each_change_of_an_input() {
        let polar = crate::sensor_fusion::polar_support::polar();
        let heavy = polar.with_total_mass(Mass::from_kilograms(600.));
        let [near, far] = [10., 20.].map(Length::from_kilometers);
        let [low, high] = [1000., 2000.].map(Length::from_meters);
        let [zero, one] = [0., 1.].map(Speed::from_meters_per_second);
        let cache = NavigationCache::default();
        for (polar, distance, altitude, mac_cready, tailwind, crosswind) in [
            (polar, near, low, zero, zero, zero),
            (polar, near, low, zero, zero, zero),
            (heavy, near, low, zero, zero, zero),
            (heavy, far, low, zero, zero, zero),
            (heavy, far, high, zero, zero, zero),
            (heavy, far, high, one, zero, zero),
            (heavy, far, high, one, one, zero),
            (heavy, far, high, one, one, one),
            (polar, near, low, zero, zero, zero),
        ] {
            assert_eq!(
                cache.solve_glide(&polar, distance, altitude, mac_cready, tailwind, crosswind),
                polar.solve_glide(distance, altitude, mac_cready, tailwind, crosswind)
            );
        }
    }
}
