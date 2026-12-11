use crate::cheap_ruler::wrap;
use crate::{CheapRuler, LatLon, PointOnLine};
use updraft_units::Length;

/// One canonical exterior ring without a repeated closing vertex.
#[derive(Clone, Debug, PartialEq)]
pub struct Polygon {
    vertices: Vec<LatLon>,
}

impl Polygon {
    /// Creates a ring with at least three distinct vertices.
    ///
    /// Repeated closing vertices are removed. Returns `None` when fewer than
    /// three distinct vertices remain. This does not check for self-intersections.
    pub fn from_vertices(mut vertices: Vec<LatLon>) -> Option<Self> {
        let first = *vertices.first()?;
        let second = *vertices.iter().find(|&&vertex| vertex != first)?;
        if !vertices
            .iter()
            .any(|&vertex| vertex != first && vertex != second)
        {
            return None;
        }
        while vertices.last() == Some(&first) {
            vertices.pop();
        }

        Some(Self { vertices })
    }

    /// Returns the vertices of the polygon.
    pub fn vertices(&self) -> &[LatLon] {
        &self.vertices
    }

    /// Whether `point` lies inside the ring.
    ///
    /// The test uses the even-odd rule: a point is inside when a ray from
    /// the point crosses the ring an odd number of times. A region that a
    /// self-intersecting ring covers twice is therefore outside. The result
    /// does not depend on the ring direction. The result for a point
    /// exactly on an edge is unspecified.
    ///
    /// Edges are straight lines in latitude and longitude. A ring can cross
    /// the antimeridian. Rings that contain a pole or that span 180° of
    /// longitude or more are not supported.
    pub fn contains(&self, point: LatLon) -> bool {
        // The test works in radians of longitude and latitude relative to
        // the first vertex. The vertex longitudes continue across the
        // antimeridian without a jump. Because the ring spans less than 180°,
        // only one copy of `point` in steps of 360° can be inside the ring.
        let origin = self.vertices[0];
        let point_x = wrap((point.longitude() - origin.longitude()).as_radians());
        let point_y = point.latitude().as_radians();

        let mut inside = false;
        let mut x = 0.;
        let mut previous_vertex = origin;
        let mut previous = (-point_x, origin.latitude().as_radians() - point_y);
        for &vertex in self.vertices[1..].iter().chain([&origin]) {
            x += wrap((vertex.longitude() - previous_vertex.longitude()).as_radians());
            previous_vertex = vertex;
            let current = (x - point_x, vertex.latitude().as_radians() - point_y);
            // Count the edges that cross the ray from `point` to the east.
            if (current.1 > 0.) != (previous.1 > 0.) {
                let crossing_x =
                    previous.0 - previous.1 * (current.0 - previous.0) / (current.1 - previous.1);
                if crossing_x > 0. {
                    inside = !inside;
                }
            }
            previous = current;
        }
        inside
    }

    /// The point on the ring that is closest to `point`.
    ///
    /// The search also measures from a point inside the ring. Create `ruler`
    /// at the latitude of `point`. The [`PointOnLine::index`] of the result
    /// is the index of the first vertex of the closest edge. The last index
    /// is the closing edge from the last vertex back to the first vertex.
    /// The longitude of the result is not normalized.
    pub fn closest_boundary_point(&self, ruler: &CheapRuler, point: LatLon) -> PointOnLine {
        let next_vertices = self.vertices.iter().cycle().skip(1);
        let edges = self.vertices.iter().zip(next_vertices).enumerate();

        // Squared distances have the same order and skip a square root for
        // each edge.
        let mut closest = (point, 0, 0., f64::INFINITY);
        for (index, (&a, &b)) in edges {
            let (candidate, t) = ruler.closest_point_on_segment(point, a, b);
            let squared_distance = ruler.squared_distance(point, candidate);
            if squared_distance < closest.3 {
                closest = (candidate, index, t, squared_distance);
            }
        }

        let (point, index, t, squared_distance) = closest;
        PointOnLine {
            point,
            index,
            t: t.clamp(0., 1.),
            distance: Length::from_meters(squared_distance.sqrt()),
        }
    }

    /// Convert the polygon to GeoJSON coordinates with a repeated closing vertex.
    pub fn to_geojson_coordinates(&self) -> Vec<[f64; 2]> {
        self.vertices
            .iter()
            .chain(self.vertices.first())
            .copied()
            .map(LatLon::to_geojson_coordinate)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;
    use claims::{assert_none, assert_some};
    use updraft_units::Angle;

    const A: LatLon = LatLon::from_degrees(50., 10.);
    const B: LatLon = LatLon::from_degrees(50., 11.);
    const C: LatLon = LatLon::from_degrees(51., 10.);

    #[test]
    fn rejects_rings_with_fewer_than_three_distinct_vertices() {
        for vertices in [vec![], vec![A], vec![A; 4], vec![A, B], vec![A, B, A, B, A]] {
            assert_none!(Polygon::from_vertices(vertices));
        }
    }

    #[test]
    fn removes_closing_vertices_and_preserves_ring_order() {
        for vertices in [vec![A, B, C], vec![A, B, C, A], vec![A, B, C, A, A]] {
            let polygon = assert_some!(Polygon::from_vertices(vertices));
            assert_eq!(polygon.vertices(), &[A, B, C]);
            let coordinates = [A, B, C, A].map(LatLon::to_geojson_coordinate);
            assert_eq!(polygon.to_geojson_coordinates(), coordinates);
        }
    }

    fn polygon(vertices: &[(f64, f64)]) -> Polygon {
        let vertices = vertices
            .iter()
            .map(|&(latitude, longitude)| LatLon::from_degrees(latitude, longitude))
            .collect();
        assert_some!(Polygon::from_vertices(vertices))
    }

    fn contains(polygon: &Polygon, latitude: f64, longitude: f64) -> bool {
        polygon.contains(LatLon::from_degrees(latitude, longitude))
    }

    #[test]
    fn contains_points_inside_the_ring() {
        let square = [(50., 10.), (50., 11.), (51., 11.), (51., 10.)];
        let reversed: Vec<_> = square.iter().rev().copied().collect();
        for polygon in [polygon(&square), polygon(&reversed)] {
            assert!(contains(&polygon, 50.5, 10.5));
            assert!(!contains(&polygon, 50.5, 11.5));
            assert!(!contains(&polygon, 52., 10.5));
        }
    }

    #[test]
    fn excludes_points_on_the_other_side_of_the_globe() {
        let square = polygon(&[(50., 10.), (50., 11.), (51., 11.), (51., 10.)]);
        assert!(!contains(&square, 50.5, -169.5));
        assert!(!contains(&square, 50.5, 190.5));
    }

    #[test]
    fn excludes_points_in_a_concave_notch() {
        let polygon = polygon(&[
            (50., 10.),
            (50., 13.),
            (53., 13.),
            (53., 12.),
            (51., 12.),
            (51., 11.),
            (53., 11.),
            (53., 10.),
        ]);
        assert!(contains(&polygon, 52., 10.5));
        assert!(contains(&polygon, 52., 12.5));
        assert!(contains(&polygon, 50.5, 11.5));
        assert!(!contains(&polygon, 52., 11.5));
    }

    #[test]
    fn uses_the_even_odd_rule_for_self_intersecting_rings() {
        // A pentagram covers its center twice.
        let vertices: Vec<_> = [0., 2., 4., 1., 3.]
            .iter()
            .map(|&k: &f64| {
                let angle = (90. + 72. * k).to_radians();
                (50. + angle.sin(), 10. + angle.cos())
            })
            .collect();
        let polygon = polygon(&vertices);
        assert!(contains(&polygon, 50.9, 10.));
        assert!(!contains(&polygon, 50., 10.));
    }

    #[test]
    fn contains_points_across_the_antimeridian() {
        let polygon = polygon(&[(50., 179.), (50., 181.), (51., -179.), (51., 179.)]);
        assert!(contains(&polygon, 50.5, 180.));
        assert!(contains(&polygon, 50.5, -180.));
        assert!(contains(&polygon, 50.5, 179.5));
        assert!(contains(&polygon, 50.5, -179.5));
        assert!(!contains(&polygon, 50.5, 178.5));
        assert!(!contains(&polygon, 50.5, -178.5));
        assert!(!contains(&polygon, 50.5, 0.));
    }

    fn closest(polygon: &Polygon, latitude: f64, longitude: f64) -> (LatLon, PointOnLine) {
        let point = LatLon::from_degrees(latitude, longitude);
        let ruler = CheapRuler::new(point.latitude());
        (point, polygon.closest_boundary_point(&ruler, point))
    }

    fn assert_closest(polygon: &Polygon, point: (f64, f64), expected: (f64, f64), index: usize) {
        let (point, closest) = closest(polygon, point.0, point.1);
        let expected = LatLon::from_degrees(expected.0, expected.1);
        let ruler = CheapRuler::new(point.latitude());
        assert_eq!(closest.index, index);
        assert_relative_eq!(
            ruler.distance(closest.point, expected).as_meters(),
            0.,
            epsilon = 1e-6
        );
        assert_relative_eq!(
            closest.distance.as_meters(),
            ruler.distance(point, expected).as_meters(),
            epsilon = 1e-6
        );
    }

    #[test]
    fn closest_boundary_point_from_outside() {
        let square = polygon(&[(50., 10.), (50., 11.), (51., 11.), (51., 10.)]);
        assert_closest(&square, (50.5, 12.), (50.5, 11.), 1);
        assert_closest(&square, (52., 10.5), (51., 10.5), 2);
        assert_closest(&square, (52., 12.), (51., 11.), 1);
    }

    #[test]
    fn closest_boundary_point_on_the_closing_edge() {
        let square = polygon(&[(50., 10.), (50., 11.), (51., 11.), (51., 10.)]);
        let (_, closest) = closest(&square, 50.5, 9.);
        assert_eq!(closest.index, 3);
        assert_relative_eq!(closest.t, 0.5, epsilon = 1e-12);
        assert_closest(&square, (50.5, 9.), (50.5, 10.), 3);
    }

    #[test]
    fn closest_boundary_point_from_inside() {
        let square = polygon(&[(50., 10.), (50., 11.), (51., 11.), (51., 10.)]);
        assert_closest(&square, (50.5, 10.1), (50.5, 10.), 3);
        let (_, closest) = closest(&square, 50.5, 10.1);
        let ruler = CheapRuler::new(Angle::from_degrees(50.5));
        let expected = ruler.distance(
            LatLon::from_degrees(50.5, 10.),
            LatLon::from_degrees(50.5, 10.1),
        );
        assert_relative_eq!(
            closest.distance.as_meters(),
            expected.as_meters(),
            epsilon = 1e-6
        );
    }

    #[test]
    fn closest_boundary_point_across_the_antimeridian() {
        let polygon = polygon(&[(50., 179.), (50., 181.), (51., -179.), (51., 179.)]);
        assert_closest(&polygon, (50.5, 178.), (50.5, 179.), 3);
        assert_closest(&polygon, (50.5, -178.), (50.5, -179.), 1);
    }
}
