//! Points and tracks on a flat map around a center.
//!
//! The map shows each position at its geodesic distance and direction from the center. This is an
//! azimuthal equidistant projection. Circles around the center and lines through it thus have their
//! exact shape.

use updraft_geo::LatLon;
use updraft_units::{Angle, Length};

/// A point in meters from the center of the map.
#[derive(Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    /// Places a position on the map around `center`, with the y axis in `direction` and the x axis to
    /// the right of it.
    pub fn new(center: LatLon, direction: Angle, position: LatLon) -> Self {
        let (distance, bearing) = center.distance_bearing(position);
        Self::at(distance, bearing - direction)
    }

    /// Places a point at this distance from the center and at this angle to the right of the y axis.
    pub fn at(distance: Length, angle: Angle) -> Self {
        let (sin, cos) = angle.sin_cos();
        let distance = distance.as_meters();
        Self {
            x: distance * sin,
            y: distance * cos,
        }
    }

    pub fn distance_from_center(self) -> Length {
        Length::from_meters(self.x.hypot(self.y))
    }

    /// Returns the angle to the y axis on either side, from 0° to 180°. It is 0° at the center.
    pub fn angle_from_axis(self) -> Angle {
        // At the center, `y` can be -0, for which `atan2()` returns 180°.
        let y = if self.y == 0. { 0. } else { self.y };
        Angle::from_radians(self.x.abs().atan2(y))
    }
}

/// The straight line between two points. A place on it is a fraction of the way from `from` to `to`.
#[derive(Clone, Copy)]
pub struct Track {
    pub from: Point,
    pub to: Point,
}

impl Track {
    /// Returns exactly `from` for 0 and exactly `to` for 1.
    pub fn point_at(self, fraction: f64) -> Point {
        let interpolate = |from: f64, to: f64| from * (1. - fraction) + to * fraction;
        Point {
            x: interpolate(self.from.x, self.to.x),
            y: interpolate(self.from.y, self.to.y),
        }
    }

    /// Returns the fractions where the track crosses a circle around the center.
    ///
    /// They can be outside of 0 to 1, where the extended track crosses the circle. They are not finite
    /// when it does not cross the circle.
    pub fn circle_crossings(self, radius: f64) -> [f64; 2] {
        let (Point { x, y }, (dx, dy)) = (self.from, self.vector());
        let a = dx * dx + dy * dy;
        let b = x * dx + y * dy;
        let c = x * x + y * y - radius * radius;
        let root = (b * b - a * c).sqrt();
        [(-b - root) / a, (-b + root) / a]
    }

    /// Returns the fraction where the track crosses the line through the center at an angle to the y
    /// axis.
    ///
    /// It can be outside of 0 to 1, where the extended track crosses the line. It is not finite when
    /// the track is parallel to the line.
    pub fn center_line_crossing(self, angle: Angle) -> f64 {
        let (sin, cos) = angle.sin_cos();
        let (dx, dy) = self.vector();
        (cos * self.from.x - sin * self.from.y) / (sin * dy - cos * dx)
    }

    fn vector(self) -> (f64, f64) {
        (self.to.x - self.from.x, self.to.y - self.from.y)
    }
}

/// Whether a track is clearly outside of a circle. This is much faster than the geodesic distances of a
/// [`Point`].
///
/// By the triangle inequality, each position on the track is at least
/// `(from_distance + to_distance - length) / 2` from the center. The distances are those on a sphere,
/// which differ from the WGS84 ellipsoid by less than about 0.6 %. The margins of 1 % make sure that the
/// result is `false` for each track that reaches the circle.
pub fn is_clear_of_circle(center: LatLon, radius: Length, from: LatLon, to: LatLon) -> bool {
    let center_distances = from.haversine_distance(center) + to.haversine_distance(center);
    let length = from.haversine_distance(to);
    (center_distances * 0.99 - length * 1.01) / 2. > radius
}
