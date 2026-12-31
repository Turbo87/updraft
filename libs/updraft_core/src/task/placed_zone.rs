//! The zones of a task at the places of its points.

use super::zone::{Zone, ZoneStyle};
use super::{Task, TaskPoint};
use updraft_geo::LatLon;
use updraft_obs_zone::{LineZone, SectorZone, ZoneVisit};
use updraft_units::{Angle, Length};

const HALF_CIRCLE: Angle = Angle::from_degrees(180.);

/// The smallest part of a track that a visit to a zone needs after the previous event.
///
/// The end of a visit and the previous event can be at the same place with a small rounding error. For
/// example, the first turnpoint can have the same cylinder as the start. The exit that starts the task
/// must not also reach this turnpoint.
const MIN_PART: f64 = 1e-9;

/// The zone of a task point at its place and with its direction.
#[derive(Clone, Debug)]
pub enum PlacedZone {
    /// A line that counts in the direction of the leg.
    Line(LineZone),
    Sector(SectorZone),
}

impl PlacedZone {
    /// Returns the zone of each point of `task`.
    ///
    /// When the other points are at the same place, a line is `None`, and so is a sector without a fixed
    /// direction. Only the full circles of such a sector stay.
    pub fn of_task(task: &Task) -> Vec<Option<Self>> {
        let zones = task.point_zones().enumerate();
        let zones = zones.map(|(index, zone)| Self::new(&task.points, index, &zone));
        zones.collect()
    }

    fn new(points: &[TaskPoint], index: usize, zone: &Zone) -> Option<Self> {
        let center = position(&points[index])?;
        let legs = Legs::new(points, index);
        let axis = axis(points, index, zone, &legs);
        let outer_radius = zone.r1_meters.map(Length::from_meters);
        if zone.line {
            let leg = match index {
                0 => legs.next?,
                _ => legs.previous? + HALF_CIRCLE,
            };
            return Some(Self::Line(LineZone {
                center,
                direction: line_direction(axis?, leg),
                half_length: outer_radius?,
            }));
        }
        let sector = SectorZone {
            center,
            axis: axis.unwrap_or_default(),
            outer_radius,
            outer_half_angle: Angle::from_degrees(zone.a1_degrees),
            inner_radius: Length::from_meters(zone.r2_meters),
            inner_half_angle: Angle::from_degrees(zone.a2_degrees),
        };
        let sector = match axis {
            Some(_) => sector,
            None => full_circles(sector)?,
        };
        Some(Self::Sector(sector))
    }

    /// Returns where the track between two positions starts the task, as a fraction of the way from the
    /// first position (0) to the second one (1).
    ///
    /// This is the first crossing of the line, or the first exit from another zone. With `after`, only the
    /// part of the track after this fraction counts.
    pub fn start(&self, from: LatLon, to: LatLon, after: Option<f64>) -> Option<f64> {
        let is_after = |fraction: &f64| after.is_none_or(|after| *fraction > after);
        match self {
            Self::Line(line) => line.crossing(from, to).filter(is_after),
            Self::Sector(sector) => {
                let visits = sector.visits(from, to).into_iter();
                visits.filter_map(|visit| visit.exit).find(is_after)
            }
        }
    }

    /// Returns where the track between two positions starts the task for the last time, in the same way as
    /// [`Self::start()`].
    pub fn last_start(&self, from: LatLon, to: LatLon) -> Option<f64> {
        match self {
            Self::Line(line) => line.crossing(from, to),
            Self::Sector(sector) => {
                let visits = sector.visits(from, to).into_iter();
                visits.rev().find_map(|visit| visit.exit)
            }
        }
    }

    /// Returns whether the glider is back in front of the start after the track between two positions.
    ///
    /// The track then crosses the line in the opposite direction, or ends in another zone.
    pub fn undoes_start(&self, from: LatLon, to: LatLon) -> bool {
        match self {
            Self::Line(line) => {
                let direction = line.direction + HALF_CIRCLE;
                let backward = LineZone { direction, ..*line };
                backward.crossing(from, to).is_some()
            }
            Self::Sector(sector) => sector.contains(to),
        }
    }

    /// Returns where the track between two positions reaches a turnpoint or the finish, as a fraction of the
    /// way from the first position (0) to the second one (1).
    ///
    /// This is the first crossing of the line, or the first entry into another zone. `after` is the
    /// fraction at which the glider reached the previous point on this track. Only the part after it counts
    /// then, and a glider that is already in the zone reaches the point at this fraction.
    pub fn arrival(&self, from: LatLon, to: LatLon, after: Option<f64>) -> Option<f64> {
        match self {
            Self::Line(line) => {
                let crossing = line.crossing(from, to);
                crossing.filter(|fraction| after.is_none_or(|after| *fraction >= after))
            }
            Self::Sector(sector) => {
                let mut visits = sector.visits(from, to).into_iter();
                let Some(after) = after else {
                    return visits.find_map(|visit| visit.entry);
                };
                let visit =
                    visits.find(|visit| visit.exit.is_none_or(|exit| exit > after + MIN_PART))?;
                Some(visit.entry.map_or(after, |entry| entry.max(after)))
            }
        }
    }

    /// Returns where the track between two positions first crosses the line or enters another zone, as a fraction of
    /// the way from the first position (0) to the second one (1). With `after`, only the part of the track after this
    /// fraction counts.
    ///
    /// In contrast to [`Self::arrival()`], a glider that is already in the zone must leave it first.
    pub fn entry(&self, from: LatLon, to: LatLon, after: Option<f64>) -> Option<f64> {
        let is_after = |fraction: &f64| after.is_none_or(|after| *fraction > after);
        match self {
            Self::Line(line) => line.crossing(from, to).filter(is_after),
            Self::Sector(sector) => {
                let visits = sector.visits(from, to).into_iter();
                visits.filter_map(|visit| visit.entry).find(is_after)
            }
        }
    }

    /// Returns each visit to the zone on the track between two positions, see [`SectorZone::visits()`]. A line has
    /// no visits.
    pub fn visits(&self, from: LatLon, to: LatLon) -> Vec<ZoneVisit> {
        match self {
            Self::Line(_) => Vec::new(),
            Self::Sector(sector) => sector.visits(from, to),
        }
    }

    /// Whether a position is in the zone. A line contains no position.
    pub fn contains(&self, position: LatLon) -> bool {
        match self {
            Self::Line(_) => false,
            Self::Sector(sector) => sector.contains(position),
        }
    }

    /// Whether the position at this distance and true bearing from the center is in the zone, see
    /// [`SectorZone::contains_at()`]. A line contains no position.
    pub fn contains_at(&self, distance: Length, bearing: Angle) -> bool {
        match self {
            Self::Line(_) => false,
            Self::Sector(sector) => sector.contains_at(distance, bearing),
        }
    }

    /// Returns the center of the zone, or the middle of its inner edge when the center is outside of the zone.
    pub fn default_target(&self) -> LatLon {
        match self {
            Self::Line(line) => line.center,
            Self::Sector(sector) if sector.contains(sector.center) => sector.center,
            Self::Sector(sector) => sector.center.destination(sector.axis, sector.inner_radius),
        }
    }

    /// Returns the radius of the area around the center that does not belong to the zone, or `None` without such a hole. The
    /// hole can have the inner sector on one side.
    pub fn hole_radius(&self) -> Option<Length> {
        let Self::Sector(sector) = self else {
            return None;
        };
        let has_hole = sector.inner_half_angle < sector.outer_half_angle;
        Some(sector.inner_radius).filter(|radius| has_hole && *radius > Length::ZERO)
    }

    /// Returns places along the edges of the zone, see [`SectorZone::edges()`]. The list is empty for a line.
    pub fn edges(&self) -> Vec<Vec<LatLon>> {
        match self {
            Self::Line(_) => Vec::new(),
            Self::Sector(sector) => sector.edges(),
        }
    }

    /// Returns the place in the zone that is nearest to a position. This is the position itself inside of the zone. A
    /// line counts with its center.
    pub fn nearest_place(&self, position: LatLon) -> LatLon {
        match self {
            Self::Line(line) => line.center,
            Self::Sector(sector) => sector.nearest_place(position),
        }
    }

    /// Returns the distance from a position to the [nearest place](Self::nearest_place()) in the zone. This is 0 inside
    /// of it.
    pub fn distance(&self, position: LatLon) -> Length {
        position.distance(self.nearest_place(position))
    }

    /// Returns where the track between two positions crosses the line or enters another zone for the last
    /// time, as a fraction of the way from the first position (0) to the second one (1).
    pub fn last_arrival(&self, from: LatLon, to: LatLon) -> Option<f64> {
        match self {
            Self::Line(line) => line.crossing(from, to),
            Self::Sector(sector) => {
                let visits = sector.visits(from, to).into_iter();
                visits.rev().find_map(|visit| visit.entry)
            }
        }
    }
}

/// Returns the center of the zone of a point.
pub fn position(point: &TaskPoint) -> Option<LatLon> {
    let position = point.target.position()?;
    let (latitude, longitude) = (position.latitude_degrees, position.longitude_degrees);
    Some(LatLon::from_degrees(latitude, longitude))
}

/// The true directions from a task point to the nearest points of the route at another place.
struct Legs {
    previous: Option<Angle>,
    next: Option<Angle>,
}

impl Legs {
    fn new(points: &[TaskPoint], index: usize) -> Self {
        let bearing_to = |other| bearing(&points[index], other);
        Self {
            previous: points[..index].iter().rev().find_map(bearing_to),
            next: points[index + 1..].iter().find_map(bearing_to),
        }
    }
}

/// Returns the true direction from a point to another one, or `None` when both are at the same place.
fn bearing(from: &TaskPoint, to: &TaskPoint) -> Option<Angle> {
    if from.target.is_at_same_place(&to.target) {
        return None;
    }
    Some(position(from)?.bearing(position(to)?))
}

/// Returns the true direction in which the zone of a task point opens. It is opposite to the center line
/// of the zone. `None` when the direction is not fixed and the other points are at the same place.
///
/// A symmetrical zone opens away from the middle between the two legs, or from the only leg of the start
/// and of the finish. Legs in a straight line have no middle, and the zone then opens to the left of the
/// course. A neighbor at the same place gives no direction, so the next point behind it counts. A zone also
/// uses the legs when its style names a point that does not exist or is at the same place.
///
/// The direction of each leg is that at the point of the zone, as in the rules.
///
/// `zoneAxis()` in the frontend does the same, because the zones on the map follow a drag.
fn axis(points: &[TaskPoint], index: usize, zone: &Zone, legs: &Legs) -> Option<Angle> {
    let Legs { previous, next } = *legs;
    let named = match zone.style {
        ZoneStyle::Fixed => Some(Angle::from_degrees(zone.a12_degrees)),
        ZoneStyle::Symmetrical => None,
        ZoneStyle::ToNextPoint => next,
        ZoneStyle::ToPreviousPoint => previous,
        ZoneStyle::ToStartPoint => bearing(&points[index], &points[0]),
    };
    let between_legs = || match (previous, next) {
        (Some(previous), Some(next)) => {
            // From -180° up to 180° without 180°, so that a straight line always gives the same side.
            let turn = -(previous - next).normalized_signed();
            Some(previous + turn / 2.)
        }
        _ => previous.or(next),
    };
    let center_line = named.or_else(between_legs)?;
    Some(center_line + HALF_CIRCLE)
}

/// Returns the true direction in which the glider must cross a line with this [`axis()`]. It is at a right
/// angle to the line, on the side of the `leg` that starts or ends there.
fn line_direction(axis: Angle, leg: Angle) -> Angle {
    let is_backward = (axis - leg).cos() < 0.;
    if is_backward {
        axis + HALF_CIRCLE
    } else {
        axis
    }
}

/// Returns the parts of a zone that are the same in each direction, or `None` without such a part.
fn full_circles(sector: SectorZone) -> Option<SectorZone> {
    let SectorZone {
        outer_half_angle,
        inner_radius,
        inner_half_angle,
        ..
    } = sector;
    if outer_half_angle == HALF_CIRCLE {
        let has_hole = inner_half_angle == Angle::ZERO;
        let inner_half_angle = if has_hole { Angle::ZERO } else { HALF_CIRCLE };
        return Some(SectorZone {
            inner_half_angle,
            ..sector
        });
    }
    let is_cylinder = inner_half_angle == HALF_CIRCLE && inner_radius > Length::ZERO;
    is_cylinder.then_some(SectorZone {
        outer_radius: Some(inner_radius),
        outer_half_angle: HALF_CIRCLE,
        inner_radius: Length::ZERO,
        ..sector
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{NavigationTarget, RuleSet, TaskRules};
    use approx::assert_abs_diff_eq;
    use claims::{assert_none, assert_some, assert_some_eq};

    /// A longitude and a latitude, in the order of the tests for `zoneAxis()` in the frontend.
    type Place = (f64, f64);

    fn task(rule_set: RuleSet, places: &[Place]) -> Task {
        let points = (0..).zip(places);
        let points = points.map(|(id, &(longitude_degrees, latitude_degrees))| {
            let target = NavigationTarget::MapPosition {
                latitude_degrees,
                longitude_degrees,
            };
            TaskPoint::new(id, target)
        });
        Task {
            points: points.collect(),
            rules: TaskRules {
                rule_set,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    /// Returns the axis of `zone` at each point of a route in degrees.
    fn axes(zone: Zone, places: &[Place]) -> Vec<Option<f64>> {
        let points = task(RuleSet::Racing, places).points;
        let axis = |index| axis(&points, index, &zone, &Legs::new(&points, index));
        let axes = (0..points.len()).map(axis);
        // Rounded to 0.001°, so that rounding errors do not matter
        let round = |axis: Angle| (axis.as_degrees() * 1000.).round().rem_euclid(360_000.) / 1000.;
        axes.map(|axis| axis.map(round)).collect()
    }

    fn styled(style: ZoneStyle) -> Zone {
        Zone {
            style,
            a12_degrees: 30.,
            ..Zone::DAEC_KEYHOLE
        }
    }

    // The tests for `zoneAxis()` in the frontend have the same reference values.

    #[test]
    fn a_symmetrical_zone_opens_away_from_both_legs() {
        let axes = |places: &[Place; 3]| {
            let axes = axes(Zone::DAEC_KEYHOLE, places);
            <[_; 3]>::try_from(axes).unwrap().map(|it| assert_some!(it))
        };
        let right_turn = [(7., 50.), (8., 50.), (8., 49.)];
        let left_turn = [(7., 50.), (8., 50.), (8., 51.)];
        let across_the_antimeridian = [(179., 0.), (-180., 0.), (-180., 1.)];
        assert_eq!(axes(&left_turn), [269.617, 135.192, 0.]);
        assert_eq!(axes(&right_turn), [269.617, 45.192, 180.]);
        assert_eq!(axes(&[(7., 50.), (7., 51.), (7., 50.)]), [180., 0., 180.]);
        assert_eq!(axes(&across_the_antimeridian), [270., 135., 0.]);
    }

    #[test]
    fn the_direction_of_each_leg_is_that_at_the_point() {
        let places = [(7., 50.), (12., 53.), (8., 48.), (7., 50.)];
        let expected = [224.193, 38.352, 183.835, 341.411].map(Some);
        assert_eq!(axes(Zone::DAEC_KEYHOLE, &places), expected);
    }

    #[test]
    fn a_zone_opens_to_the_left_of_the_course_when_the_legs_are_in_a_straight_line() {
        for (places, expected) in [
            ([(7., 49.), (7., 50.), (7., 51.)], [180., 270., 0.]),
            ([(7., 51.), (7., 50.), (7., 49.)], [0., 90., 180.]),
            ([(6., 0.), (7., 0.), (8., 0.)], [270., 0., 90.]),
        ] {
            assert_eq!(axes(Zone::DAEC_KEYHOLE, &places), expected.map(Some));
        }
    }

    #[test]
    fn neighbors_at_the_same_place_give_no_direction() {
        let (a, b) = ((7., 50.), (8., 50.));
        for (places, expected) in [
            (
                vec![a, a, b],
                vec![Some(269.617), Some(269.617), Some(90.383)],
            ),
            (
                vec![a, b, b, a],
                [269.617, 90.383, 90.383, 269.617].map(Some).into(),
            ),
            (vec![a], vec![None]),
            (vec![a, a, a], vec![None, None, None]),
        ] {
            assert_eq!(axes(Zone::DAEC_KEYHOLE, &places), expected);
        }
    }

    #[test]
    fn a_zone_opens_away_from_the_point_of_its_style() {
        let route = [(0., 0.), (1., 0.), (1., 1.), (1., 2.)];
        for (style, expected) in [
            (ZoneStyle::Fixed, [210., 210., 210., 210.]),
            (ZoneStyle::ToNextPoint, [270., 180., 180., 0.]),
            (ZoneStyle::ToPreviousPoint, [270., 90., 0., 0.]),
        ] {
            assert_eq!(axes(styled(style), &route), expected.map(Some), "{style:?}");
        }
        // The start has no direction to itself, so its only leg counts. The ellipsoid gives 45.197°.
        let to_start = axes(styled(ZoneStyle::ToStartPoint), &route[..3]);
        assert_eq!(to_start, [270., 90., 45.197].map(Some));
    }

    #[test]
    fn a_zone_uses_the_legs_when_the_start_is_at_the_same_place() {
        let route = [(0., 0.), (1., 0.), (1., 1.), (0., 0.)];
        let symmetrical = axes(Zone::DAEC_KEYHOLE, &route);
        let to_start = axes(styled(ZoneStyle::ToStartPoint), &route);
        assert_eq!(to_start[0], symmetrical[0]);
        assert_eq!(to_start[3], symmetrical[3]);
    }

    #[test]
    fn a_line_counts_in_the_direction_of_its_leg() {
        // The task goes to the east and then to the north.
        let mut task = task(RuleSet::Fai, &[(0., 0.), (1., 0.), (1., 1.)]);
        let directions = |task: &Task| {
            let zones = PlacedZone::of_task(task);
            [0, 2].map(|index| match zones[index] {
                Some(PlacedZone::Line(line)) => line.direction.normalized_signed().as_degrees(),
                _ => panic!("The zone should be a line"),
            })
        };
        let [start, finish] = directions(&task);
        assert_abs_diff_eq!(start, 90., epsilon = 1e-9);
        assert_abs_diff_eq!(finish, 0., epsilon = 1e-9);

        // A line is the same with the opposite center line.
        for a12_degrees in [60., 240.] {
            for point in &mut task.points {
                point.zone = Some(Zone {
                    a12_degrees,
                    style: ZoneStyle::Fixed,
                    ..RuleSet::Fai.zones().start
                });
            }
            let [start, finish] = directions(&task);
            assert_abs_diff_eq!(start, 60., epsilon = 1e-9);
            assert_abs_diff_eq!(finish, 60., epsilon = 1e-9);
        }
    }

    #[test]
    fn an_entry_needs_a_track_from_outside_of_the_zone() {
        let center = LatLon::from_degrees(50., 7.);
        let zone = PlacedZone::Sector(SectorZone {
            center,
            axis: Angle::ZERO,
            outer_radius: Some(Length::from_kilometers(10.)),
            outer_half_angle: Angle::from_degrees(45.),
            inner_radius: Length::from_kilometers(1.),
            inner_half_angle: HALF_CIRCLE,
        });
        // The track leaves the inner cylinder and then enters the outer sector.
        let from = center.destination(Angle::from_degrees(90.), Length::from_kilometers(0.9));
        let to = center.destination(Angle::from_degrees(30.), Length::from_kilometers(5.));
        assert_some_eq!(zone.arrival(from, to, Some(0.01)), 0.01);
        let entry = assert_some!(zone.entry(from, to, Some(0.01)));
        assert_some_eq!(zone.entry(from, to, None), entry);
        assert_none!(zone.entry(from, to, Some(entry)));
        assert_none!(zone.entry(to, to, None));
    }

    #[test]
    fn only_the_full_circles_of_a_zone_count_without_a_direction() {
        let place = (7., 50.);
        let zones = PlacedZone::of_task(&task(RuleSet::Racing, &[place; 3]));
        assert_none!(&zones[0]);
        let radius = |index: usize| match &zones[index] {
            Some(PlacedZone::Sector(sector)) if sector.outer_half_angle == HALF_CIRCLE => {
                sector.outer_radius
            }
            zone => panic!("The zone should be a cylinder: {zone:?}"),
        };
        assert_some_eq!(radius(1), Length::from_meters(500.));
        assert_some_eq!(radius(2), Length::from_meters(5000.));

        let mut task = task(RuleSet::Racing, &[place]);
        let mut inner_half_angle = |zone| {
            task.points[0].zone = Some(zone);
            match PlacedZone::of_task(&task)[..] {
                [Some(PlacedZone::Sector(sector))] => Some(sector.inner_half_angle),
                _ => None,
            }
        };
        let sector = Zone {
            a2_degrees: 90.,
            ..Zone::DAEC_KEYHOLE
        };
        assert_none!(inner_half_angle(sector));
        // Around a circle with a narrow inner sector, the map shows only the outer circle.
        for (a2_degrees, expected) in [(0., 0.), (90., 180.), (180., 180.)] {
            let circle = Zone {
                a1_degrees: 180.,
                a2_degrees,
                ..sector
            };
            assert_some_eq!(inner_half_angle(circle), Angle::from_degrees(expected));
        }
    }
}
