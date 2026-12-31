use crate::flat_map::{Point, Track, is_clear_of_circle};
use std::ops::RangeInclusive;
use updraft_geo::LatLon;
use updraft_units::{Angle, Length};

/// The shortest part of a track between two limits of a zone, as a fraction of the track.
///
/// Two limits can meet the track at the same place, also at one of its ends. Rounding errors would
/// otherwise add a very short part there, and thus a false visit.
const MIN_PART: f64 = 1e-12;

/// The number of places on a full circle of [`SectorZone::edges()`], and the angle between them.
const CIRCLE_PLACES: u32 = 72;
const ARC_STEP: Angle = Angle::from_degrees(360. / CIRCLE_PLACES as f64);

/// The number of steps on each straight side of [`SectorZone::edges()`].
const SIDE_STEPS: u32 = 12;

/// A zone that is a sector, a cylinder, or both together, such as a keyhole.
///
/// It consists of two parts: the outer sector between the inner and the outer radius, and the inner
/// sector inside the inner radius. Both open in the direction of the axis. The limits belong to the
/// zone.
///
/// # Examples
///
/// ```
/// use updraft_geo::LatLon;
/// use updraft_obs_zone::SectorZone;
/// use updraft_units::{Angle, Length};
///
/// // A sector of 90° to the west without an outer limit, together with a cylinder of 500 m
/// let keyhole = SectorZone {
///     center: LatLon::from_degrees(50., 7.),
///     axis: Angle::from_degrees(270.),
///     outer_radius: None,
///     outer_half_angle: Angle::from_degrees(45.),
///     inner_radius: Length::from_meters(500.),
///     inner_half_angle: Angle::from_degrees(180.),
/// };
/// assert!(keyhole.contains(LatLon::from_degrees(50., 6.)));
/// assert!(!keyhole.contains(LatLon::from_degrees(50., 8.)));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SectorZone {
    pub center: LatLon,
    /// The true direction in which the zone opens. It goes from the center through the middle of both
    /// parts.
    pub axis: Angle,
    /// The radius of the outer sector. `None` is a sector without an outer limit.
    pub outer_radius: Option<Length>,
    /// The angle from the axis to each side of the outer sector. With 180°, this part is a full circle.
    pub outer_half_angle: Angle,
    /// The radius of the inner sector, or 0 without one. It must be smaller than the outer radius.
    pub inner_radius: Length,
    /// The angle from the axis to each side of the inner sector. With 0°, the area inside the inner
    /// radius does not belong to the zone.
    pub inner_half_angle: Angle,
}

/// A part of the track between two positions that is inside a zone.
///
/// Each value is a fraction of the way from the first position (0) to the second one (1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoneVisit {
    /// Where the track enters the zone, or `None` when the visit already includes the first
    /// position.
    pub entry: Option<f64>,
    /// Where the track leaves the zone, or `None` when the visit still includes the second
    /// position.
    pub exit: Option<f64>,
}

impl SectorZone {
    /// Whether `position` is inside the zone or on its limit.
    pub fn contains(&self, position: LatLon) -> bool {
        self.contains_point(self.point(position))
    }

    /// Whether the position at this distance and true bearing from the center is inside the zone.
    ///
    /// This is much faster than [`Self::contains()`], which calculates both values on the ellipsoid.
    pub fn contains_at(&self, distance: Length, bearing: Angle) -> bool {
        self.contains_point(Point::at(distance, bearing - self.axis))
    }

    /// Returns each visit to the zone on the straight track between two positions, in the order of the
    /// track.
    ///
    /// A track that only touches the zone has a visit. The first `entry` is `None` exactly when
    /// [`Self::contains()`] is `true` for `from`, and the last `exit` when it is `true` for `to`. The
    /// visits of consecutive tracks thus always fit together.
    pub fn visits(&self, from: LatLon, to: LatLon) -> Vec<ZoneVisit> {
        let is_clear = |radius| is_clear_of_circle(self.center, radius, from, to);
        if self.outer_radius.is_some_and(is_clear) {
            return Vec::new();
        }
        let track = Track {
            from: self.point(from),
            to: self.point(to),
        };

        let mut crossings = Vec::new();
        for radius in [self.inner_radius, self.outer_radius()] {
            crossings.extend(track.circle_crossings(radius.as_meters()));
        }
        for half_angle in [self.inner_half_angle, self.outer_half_angle] {
            crossings.extend([half_angle, -half_angle].map(|a| track.center_line_crossing(a)));
        }
        crossings.retain(|fraction| (MIN_PART..=1. - MIN_PART).contains(fraction));
        crossings.sort_unstable_by(f64::total_cmp);
        crossings.dedup_by(|next, previous| *next - *previous < MIN_PART);

        // Between two of these fractions, the track crosses no limit. The point in the middle thus tells
        // whether the complete part is inside.
        let fractions = [vec![0.], crossings, vec![1.]].concat();

        let is_inside = |fraction| self.contains_point(track.point_at(fraction));
        let mut parts: Vec<(f64, f64)> = Vec::new();
        let mut add = |start, end| match parts.last_mut() {
            Some(last) if last.1 == start => last.1 = end,
            _ => parts.push((start, end)),
        };
        for (index, &start) in fractions.iter().enumerate() {
            if is_inside(start) {
                add(start, start);
            }
            if let Some(&end) = fractions.get(index + 1)
                && is_inside(f64::midpoint(start, end))
            {
                add(start, end);
            }
        }

        let (starts_inside, ends_inside) = (is_inside(0.), is_inside(1.));
        let visits = parts.into_iter().map(|(start, end)| ZoneVisit {
            entry: (start > 0. || !starts_inside).then_some(start),
            exit: (end < 1. || !ends_inside).then_some(end),
        });
        visits.collect()
    }

    /// Returns the place in the zone that is nearest to `position`. This is `position` itself when it is inside.
    ///
    /// Each other place is on the edge, and a rounding error can put it a little outside of the zone. The search
    /// uses the same flat map as [`Self::visits()`]. For a position up to 3 outer radii away from a zone of
    /// 100 km, another place in the zone can be nearer by up to 1 cm.
    pub fn nearest_place(&self, position: LatLon) -> LatLon {
        let point = self.point(position);
        if self.contains_point(point) {
            return position;
        }
        let (distance, angle) = (point.distance_from_center(), point.angle_from_axis());
        let nearest_in_parts = self.parts().map(|(radii, half_angle)| {
            // The nearest place is in the same direction from the center, or on the side of the part.
            let is_beside = angle > half_angle;
            let direction = if is_beside { half_angle } else { angle };
            let (sin, cos) = (angle - direction).sin_cos();
            let [across, along] = [sin, cos].map(|part| distance.as_meters() * part);
            let radius = along.clamp(radii.start().as_meters(), radii.end().as_meters());
            (across.hypot(along - radius), direction, radius)
        });
        let nearest = nearest_in_parts.min_by(|a, b| a.0.total_cmp(&b.0));
        let (_, direction, radius) = nearest.expect("a zone should have an outer sector");
        let bearing = self.axis + direction * point.x.signum();
        let radius = Length::from_meters(radius);
        self.center.destination(bearing, radius)
    }

    /// Returns places along the edges of the zone. Each list goes once around a part of the zone. The places of an arc are
    /// at most 5° apart. The list is empty without an outer limit.
    ///
    /// The two parts have edges of their own, so some places can be inside of the complete zone. A rounding error can put
    /// a place a little outside of it.
    ///
    /// # Examples
    ///
    /// ```
    /// use updraft_geo::LatLon;
    /// use updraft_obs_zone::SectorZone;
    /// use updraft_units::{Angle, Length};
    ///
    /// let cylinder = SectorZone {
    ///     center: LatLon::from_degrees(50., 7.),
    ///     axis: Angle::ZERO,
    ///     outer_radius: Some(Length::from_kilometers(20.)),
    ///     outer_half_angle: Angle::from_degrees(180.),
    ///     inner_radius: Length::ZERO,
    ///     inner_half_angle: Angle::ZERO,
    /// };
    /// let edges = cylinder.edges();
    /// assert_eq!(edges.len(), 1);
    /// assert_eq!(edges[0].len(), 72);
    /// ```
    pub fn edges(&self) -> Vec<Vec<LatLon>> {
        if self.outer_radius.is_none() {
            return Vec::new();
        }
        let mut edges = Vec::new();
        for (radii, half_angle) in self.parts() {
            let (inner, outer) = (*radii.start(), *radii.end());
            let place = |radius, angle| self.center.destination(self.axis + angle, radius);
            if half_angle.as_degrees() >= 180. {
                let angles = (0..CIRCLE_PLACES).map(|index| ARC_STEP * f64::from(index));
                let circle = |radius| angles.clone().map(|angle| place(radius, angle)).collect();
                edges.push(circle(outer));
                if inner > Length::ZERO {
                    edges.push(circle(inner));
                }
                continue;
            }
            let count = (half_angle * 2. / ARC_STEP).ceil().max(1.) as u32;
            let part = |index: u32, count: u32| f64::from(index) / f64::from(count);
            let angle = |index| half_angle * (2. * part(index, count) - 1.);
            let radius = |index| inner + (outer - inner) * part(index, SIDE_STEPS);
            let outer_arc = (0..count).map(|index| place(outer, angle(index)));
            let right_side = (1..=SIDE_STEPS).rev();
            let right_side = right_side.map(|index| place(radius(index), half_angle));
            let inner_arc = (1..=count).rev().filter(|_| inner > Length::ZERO);
            let inner_arc = inner_arc.map(|index| place(inner, angle(index)));
            let left_side = (0..SIDE_STEPS).map(|index| place(radius(index), -half_angle));
            let edge = outer_arc.chain(right_side).chain(inner_arc);
            edges.push(edge.chain(left_side).collect());
        }
        edges
    }

    fn outer_radius(&self) -> Length {
        self.outer_radius
            .unwrap_or(Length::from_meters(f64::INFINITY))
    }

    fn point(&self, position: LatLon) -> Point {
        Point::new(self.center, self.axis, position)
    }

    /// Returns the radii and the half angle of the inner sector, if the zone has one, and of the outer sector.
    fn parts(&self) -> impl Iterator<Item = (RangeInclusive<Length>, Angle)> {
        let inner = (Length::ZERO..=self.inner_radius, self.inner_half_angle);
        let inner = (self.inner_half_angle > Angle::ZERO).then_some(inner);
        let outer = self.inner_radius..=self.outer_radius();
        inner.into_iter().chain([(outer, self.outer_half_angle)])
    }

    fn contains_point(&self, point: Point) -> bool {
        let (distance, angle) = (point.distance_from_center(), point.angle_from_axis());
        let contains = |(radii, half_angle): (RangeInclusive<_>, _)| {
            radii.contains(&distance) && angle <= half_angle
        };
        self.parts().any(contains)
    }
}
