use crate::cheap_ruler::wrap;
use crate::{CheapRuler, LatLon, PointOnLine};
use updraft_units::{Angle, Length};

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

    /// The parts of `line` that are inside the ring, in order along the line.
    ///
    /// `ruler` measures the distances along the line. Create it at the
    /// latitude of the first point of `line`. A line with a length of zero
    /// has no crossings.
    ///
    /// Each crossing ends where the line leaves the ring, so crossings do
    /// not touch. A line that touches a vertex from outside has no crossing.
    /// A line on an edge is inside or outside as [`Self::contains()`] decides
    /// for the points of that part. Edges and line segments are straight in
    /// latitude and longitude, the same as in [`Self::contains()`].
    pub fn crossings(&self, ruler: &CheapRuler, line: &[LatLon]) -> Vec<Crossing> {
        let Some(&origin) = line.first() else {
            return Vec::new();
        };
        let points = plane_coordinates(origin, line);
        let mut ring = plane_coordinates(origin, &self.vertices);
        ring.push(ring[0]);

        // The distances where the line meets the ring split the line into
        // parts that are each inside or outside. A vertex of the ring that
        // is exactly on the line gives the same distance for both of its
        // edges, so a touch gives no part of zero length.
        let mut segments = Vec::with_capacity(line.len().saturating_sub(1));
        let mut distances = vec![0.];
        let mut start = 0.;
        for (pair, plane) in line.windows(2).zip(points.windows(2)) {
            let length = ruler.distance(pair[0], pair[1]).as_meters();
            let (p, q) = (plane[0], plane[1]);
            let direction = sub(q, p);
            let squared_length = dot(direction, direction);
            if squared_length > 0. {
                for edge in ring.windows(2) {
                    let (a, b) = (edge[0], edge[1]);
                    let side_a = cross(direction, sub(a, p));
                    let side_b = cross(direction, sub(b, p));
                    if side_a * side_b > 0. {
                        continue;
                    }
                    let hits = match (side_a == 0., side_b == 0.) {
                        (true, true) => [Some(a), Some(b)],
                        (true, false) => [Some(a), None],
                        (false, true) => [Some(b), None],
                        (false, false) => {
                            let u = side_a / (side_a - side_b);
                            [Some((a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)), None]
                        }
                    };
                    for hit in hits.into_iter().flatten() {
                        let t = dot(sub(hit, p), direction) / squared_length;
                        if (0. ..=1.).contains(&t) {
                            distances.push(start + length * t);
                        }
                    }
                }
            }
            segments.push((start, length, p, direction));
            start += length;
        }
        distances.push(start);
        distances.sort_unstable_by(f64::total_cmp);
        distances.dedup();

        let total = start;
        let mut crossings: Vec<(f64, f64)> = Vec::new();
        let mut segment = 0;
        let mut previous_inside = false;
        for part in distances.windows(2) {
            let middle = (part[0] + part[1]) / 2.;
            while segments[segment].0 + segments[segment].1 <= middle {
                segment += 1;
            }
            let (start, length, p, direction) = segments[segment];
            let t = (middle - start) / length;
            let point = LatLon::new(
                Angle::from_radians(p.1 + direction.1 * t),
                origin.longitude() + Angle::from_radians(p.0 + direction.0 * t),
            );
            let inside = self.contains(point);
            match crossings.last_mut() {
                Some(crossing) if inside && previous_inside => crossing.1 = part[1],
                _ if inside => crossings.push((part[0], part[1])),
                _ => {}
            }
            previous_inside = inside;
        }

        crossings
            .into_iter()
            .map(|(entry, exit)| Crossing {
                entry: (entry > 0.).then(|| Length::from_meters(entry)),
                exit: (exit < total).then(|| Length::from_meters(exit)),
            })
            .collect()
    }

    /// Convert the polygon to GeoJSON coordinates with a repeated closing vertex.
    ///
    /// The longitudes continue from vertex to vertex without a jump at the
    /// antimeridian, so a longitude can be outside ±180°. MapLibre draws an
    /// edge with a jump of almost 360° around the whole globe.
    pub fn to_geojson_coordinates(&self) -> Vec<[f64; 2]> {
        let mut previous_longitude: Option<f64> = None;
        self.vertices
            .iter()
            .chain(self.vertices.first())
            .map(|vertex| {
                let [mut longitude, latitude] = vertex.to_geojson_coordinate();
                if let Some(previous) = previous_longitude {
                    longitude += ((previous - longitude) / 360.).round() * 360.;
                }
                previous_longitude = Some(longitude);
                [longitude, latitude]
            })
            .collect()
    }
}

/// The longitude offset of each point from `origin` and its latitude, in
/// radians.
///
/// The longitudes continue from point to point without a jump at the
/// antimeridian.
fn plane_coordinates(origin: LatLon, points: &[LatLon]) -> Vec<(f64, f64)> {
    let mut x = 0.;
    let mut previous = origin;
    points
        .iter()
        .map(|&point| {
            x += wrap((point.longitude() - previous.longitude()).as_radians());
            previous = point;
            (x, point.latitude().as_radians())
        })
        .collect()
}

fn sub(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (a.0 - b.0, a.1 - b.1)
}

fn dot(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.0 * b.0 + a.1 * b.1
}

fn cross(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

/// One part of a line that is inside a [`Polygon`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing {
    /// The distance along the line where it enters the polygon, or `None`
    /// when the line starts inside.
    pub entry: Option<Length>,
    /// The distance along the line where it leaves the polygon, or `None`
    /// when the line ends inside.
    pub exit: Option<Length>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;
    use claims::{assert_none, assert_some};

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

    #[test]
    fn geojson_coordinates_continue_across_the_antimeridian() {
        let polygon = polygon(&[(50., 179.5), (50., -179.5), (51., -179.5), (51., 179.5)]);
        let coordinates = [
            [179.5, 50.],
            [180.5, 50.],
            [180.5, 51.],
            [179.5, 51.],
            [179.5, 50.],
        ];
        assert_eq!(polygon.to_geojson_coordinates(), coordinates);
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

    fn line(points: &[(f64, f64)]) -> Vec<LatLon> {
        points
            .iter()
            .map(|&(latitude, longitude)| LatLon::from_degrees(latitude, longitude))
            .collect()
    }

    /// The crossings of `line` in meters, with a ruler at the first point.
    fn crossings(polygon: &Polygon, line: &[LatLon]) -> Vec<(Option<f64>, Option<f64>)> {
        let latitude = line.first().map_or(Angle::ZERO, |point| point.latitude());
        let ruler = CheapRuler::new(latitude);
        polygon
            .crossings(&ruler, line)
            .into_iter()
            .map(|crossing| {
                (
                    crossing.entry.map(Length::as_meters),
                    crossing.exit.map(Length::as_meters),
                )
            })
            .collect()
    }

    /// The distance in meters along `line` to the point `(latitude, longitude)`
    /// on its segment `index`.
    fn along(line: &[LatLon], index: usize, latitude: f64, longitude: f64) -> f64 {
        let ruler = CheapRuler::new(line[0].latitude());
        let point = LatLon::from_degrees(latitude, longitude);
        ruler.line_distance(&line[..=index]).as_meters()
            + ruler.distance(line[index], point).as_meters()
    }

    fn assert_crossings(
        polygon: &Polygon,
        line: &[LatLon],
        expected: &[(Option<f64>, Option<f64>)],
    ) {
        let actual = crossings(polygon, line);
        assert_eq!(actual.len(), expected.len(), "{actual:?}");
        for (actual, expected) in actual.iter().zip(expected) {
            assert_eq!(actual.0.is_some(), expected.0.is_some(), "{actual:?}");
            assert_eq!(actual.1.is_some(), expected.1.is_some(), "{actual:?}");
            if let (Some(actual), Some(expected)) = (actual.0, expected.0) {
                assert_relative_eq!(actual, expected, epsilon = 1e-6);
            }
            if let (Some(actual), Some(expected)) = (actual.1, expected.1) {
                assert_relative_eq!(actual, expected, epsilon = 1e-6);
            }
        }
    }

    const SQUARE: [(f64, f64); 4] = [(50., 10.), (50., 11.), (51., 11.), (51., 10.)];

    #[test]
    fn crossings_of_a_line_through_the_ring() {
        let square = polygon(&SQUARE);
        let line = line(&[(50.5, 9.5), (50.5, 11.5)]);
        let entry = along(&line, 0, 50.5, 10.);
        let exit = along(&line, 0, 50.5, 11.);
        assert_crossings(&square, &line, &[(Some(entry), Some(exit))]);
    }

    #[test]
    fn crossings_of_a_line_outside_the_ring() {
        let square = polygon(&SQUARE);
        assert_crossings(&square, &line(&[(52., 9.5), (52., 11.5)]), &[]);
        assert_crossings(&square, &line(&[]), &[]);
    }

    #[test]
    fn crossings_are_open_where_the_line_starts_or_ends_inside() {
        let square = polygon(&SQUARE);
        let starts_inside = line(&[(50.5, 10.5), (50.5, 11.5)]);
        let exit = along(&starts_inside, 0, 50.5, 11.);
        assert_crossings(&square, &starts_inside, &[(None, Some(exit))]);

        let ends_inside = line(&[(50.5, 9.5), (50.5, 10.5)]);
        let entry = along(&ends_inside, 0, 50.5, 10.);
        assert_crossings(&square, &ends_inside, &[(Some(entry), None)]);

        let inside = line(&[(50.2, 10.2), (50.8, 10.8)]);
        assert_crossings(&square, &inside, &[(None, None)]);
    }

    #[test]
    fn crossings_of_a_line_that_leaves_and_enters_again() {
        // The notch between longitude 11 and 12 is open to the north.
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
        let line = line(&[(52., 9.5), (52., 13.5)]);
        let crossings = [
            (
                Some(along(&line, 0, 52., 10.)),
                Some(along(&line, 0, 52., 11.)),
            ),
            (
                Some(along(&line, 0, 52., 12.)),
                Some(along(&line, 0, 52., 13.)),
            ),
        ];
        assert_crossings(&polygon, &line, &crossings);
    }

    #[test]
    fn crossings_follow_the_line_across_its_vertices() {
        let square = polygon(&SQUARE);
        let line = line(&[(50.5, 9.5), (50.5, 10.5), (52., 10.5)]);
        let entry = along(&line, 0, 50.5, 10.);
        let exit = along(&line, 1, 51., 10.5);
        assert_crossings(&square, &line, &[(Some(entry), Some(exit))]);
    }

    #[test]
    fn crossings_of_a_line_through_a_vertex_of_the_ring() {
        let square = polygon(&SQUARE);
        // The line touches the corner at (51, 11) from outside.
        assert_crossings(&square, &line(&[(50.5, 11.5), (51.5, 10.5)]), &[]);
        // The line enters and leaves at the corners (50, 10) and (51, 11).
        let diagonal = line(&[(49.5, 9.5), (51.5, 11.5)]);
        let entry = along(&diagonal, 0, 50., 10.);
        let exit = along(&diagonal, 0, 51., 11.);
        assert_crossings(&square, &diagonal, &[(Some(entry), Some(exit))]);
    }

    #[test]
    fn crossings_of_a_line_with_a_vertex_on_the_ring() {
        let square = polygon(&SQUARE);
        let line = line(&[(50.5, 9.5), (50.5, 10.), (50.5, 10.5)]);
        let entry = along(&line, 1, 50.5, 10.);
        assert_crossings(&square, &line, &[(Some(entry), None)]);
    }

    #[test]
    fn crossings_of_a_line_along_an_edge() {
        // `Polygon::contains()` counts the points on the south edge of the
        // square as inside and the points on the north edge as outside.
        let square = polygon(&SQUARE);
        let south = line(&[(50., 9.5), (50., 11.5)]);
        let entry = along(&south, 0, 50., 10.);
        let exit = along(&south, 0, 50., 11.);
        assert_crossings(&square, &south, &[(Some(entry), Some(exit))]);

        assert_crossings(&square, &line(&[(51., 9.5), (51., 11.5)]), &[]);

        let south_then_north = line(&[(50., 9.5), (50., 10.5), (50.5, 10.5)]);
        let entry = along(&south_then_north, 0, 50., 10.);
        assert_crossings(&square, &south_then_north, &[(Some(entry), None)]);

        let onto_south_edge = line(&[(49.5, 10.5), (50., 10.5), (50., 11.5)]);
        let entry = along(&onto_south_edge, 0, 50., 10.5);
        let exit = along(&onto_south_edge, 1, 50., 11.);
        assert_crossings(&square, &onto_south_edge, &[(Some(entry), Some(exit))]);
    }

    #[test]
    fn crossings_skip_repeated_points_of_the_line() {
        let square = polygon(&SQUARE);
        let line = line(&[(50.5, 9.5), (50.5, 9.5), (50.5, 10.5), (50.5, 10.5)]);
        let entry = along(&line, 1, 50.5, 10.);
        assert_crossings(&square, &line, &[(Some(entry), None)]);
        assert_crossings(&square, &[LatLon::from_degrees(50.5, 10.5)], &[]);
    }

    #[test]
    fn crossings_across_the_antimeridian() {
        let polygon = polygon(&[(50., 179.), (50., 181.), (51., -179.), (51., 179.)]);
        for (west, east) in [(178.5, -178.5), (178.5, 181.5), (-181.5, -178.5)] {
            let line = line(&[(50.5, west), (50.5, east)]);
            let entry = along(&line, 0, 50.5, 179.);
            let exit = along(&line, 0, 50.5, 181.);
            assert_crossings(&polygon, &line, &[(Some(entry), Some(exit))]);
        }
    }
}
