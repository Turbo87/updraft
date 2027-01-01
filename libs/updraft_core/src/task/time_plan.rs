//! The places in the areas of an AAT where the flight takes the available time.
//!
//! The rest of the route can have each length between the shortest and the longest way through the areas. Each target is
//! at the same part of the way between its places on these two routes, and this part follows from the available time.

mod earth_vector;
mod equal_distance;
mod prediction;

use super::placed_zone::PlacedZone;
use super::progress::Course;
use earth_vector::EarthVector;
use equal_distance::{EqualDistance, search};
pub use prediction::Prediction;
use updraft_geo::LatLon;
use updraft_units::{Angle, Length};

/// The number of steps of a [`search()`]. Half of the range remains after a step, so a place is exact to less than 1 m.
const SEARCH_STEPS: u32 = 18;

/// The number of steps of a [`search()`] near or up to the edge of an area. An error of some meters does not matter there.
const EDGE_STEPS: u32 = 10;

/// The ways through the areas of a course that the time plan needs. They do not depend on the glider.
#[derive(Debug)]
pub struct TimePlan {
    /// The points after the start in their order. The last one is the finish.
    points: Vec<PlanPoint>,
    /// The length in meters by which the last leg is shorter than the way to the center of the finish.
    finish_reduction: f64,
}

/// An area, or a point that counts only with one place, such as the finish or an area with a manual target.
#[derive(Debug)]
struct PlanPoint {
    zone: Option<PlacedZone>,
    center: EarthVector,
    /// The place that counts without a [zone](Self::zone).
    place: LatLon,
    /// The places on each edge of the zone. The last place of an edge comes directly before the first one.
    edges: Vec<Vec<EdgePlace>>,
}

#[derive(Clone, Copy, Debug)]
struct EdgePlace {
    place: EarthVector,
    /// The length of the shortest way from this place through the later areas to the finish in meters.
    shortest: f64,
    /// The length of the longest way through the later areas in the same way.
    longest: f64,
}

impl EdgePlace {
    /// Returns the place at a fraction of the way to the next place on the edge. Its longest way is not known.
    fn between(self, next: &Self, fraction: f64) -> Self {
        Self {
            place: self.place.between(next.place, fraction),
            shortest: self.shortest + (next.shortest - self.shortest) * fraction,
            longest: f64::NAN,
        }
    }
}

/// The places on the shortest and on the longest route through these points.
struct Range<'a> {
    points: &'a [PlanPoint],
    shortest: Vec<EarthVector>,
    longest: Vec<EarthVector>,
}

/// The state of the flight for which the plan finds the targets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanInputs {
    /// The place where the leg to the next area begins: the start, or the place that counts in the area before.
    pub previous: LatLon,
    /// The place where the glider reached the next area, or `None` before this.
    pub entry: Option<LatLon>,
    pub now: PlanMoment,
    /// The moment at the reached place in the next area that gives the longest task distance.
    pub best: Option<PlanMoment>,
}

/// A place of the glider with the values of the plan at this time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanMoment {
    pub place: LatLon,
    pub prediction: Prediction,
    pub available_seconds: f64,
}

impl TimePlan {
    /// Returns the plan for a course, or `None` when a point has no position.
    pub fn new(course: &Course) -> Option<Self> {
        let finish_reduction = course.finish_reduction.as_meters();
        let points = 1..course.zones.len();
        let points = points.map(|index| PlanPoint::new(course, index));
        let mut points = points.collect::<Option<Vec<_>>>()?;
        for index in (0..points.len().saturating_sub(1)).rev() {
            let (points, later) = points.split_at_mut(index + 1);
            points[index].measure_ways_to(later, finish_reduction);
        }
        Some(Self {
            points,
            finish_reduction,
        })
    }

    /// Returns the targets from the area at `next` on, and the center of the finish.
    ///
    /// When the time is too short or not known, the targets are on the shortest route. When there is too much time, they
    /// are on the longest one.
    ///
    /// The target of the next area is in front of the glider, see [`EqualDistance::in_front_of()`]. When the best place that
    /// the glider reached gives at least the same task distance, the target is at this place. It stays there also when the
    /// plan has more time later, for example after a good climb.
    pub fn targets(&self, next: usize, inputs: &PlanInputs) -> Vec<LatLon> {
        let points = &self.points[next - 1..];
        let area = PlanArea {
            plan: self,
            points,
            previous: inputs.previous.into(),
            range: Range::new(points, inputs),
        };
        let Some(best) = &inputs.best else {
            return to_targets(points, area.planned_places(&inputs.now));
        };
        let best_place = best.place.into();
        let farther = |moment| area.places_farther_than(best_place, moment);
        if let Some(places) = farther(&inputs.now)
            && farther(best).is_some()
        {
            return to_targets(points, places);
        }
        let mut targets = to_targets(points, area.places_over(best_place, &inputs.now));
        targets[0] = best.place;
        targets
    }

    /// Returns the parts to the east and to the north of each leg between these places in meters. The last leg ends where
    /// the distances of the task end.
    fn legs(
        &self,
        mut places: impl Iterator<Item = EarthVector>,
    ) -> impl Iterator<Item = [f64; 2]> {
        let mut from = places.next();
        let mut to = places.next();
        std::iter::from_fn(move || {
            let (begin, end) = (from?, to?);
            (from, to) = (to, places.next());
            let leg = begin.offset_to(end);
            if to.is_some() {
                return Some(leg);
            }
            let length = leg[0].hypot(leg[1]);
            let rest = (length - self.finish_reduction).max(0.);
            Some(leg.map(|part| {
                if length > 0. {
                    part * rest / length
                } else {
                    0.
                }
            }))
        })
    }
}

/// The next area with the rest of the route.
struct PlanArea<'a> {
    plan: &'a TimePlan,
    /// The next area and the later points.
    points: &'a [PlanPoint],
    /// See [`PlanInputs::previous`].
    previous: EarthVector,
    range: Range<'a>,
}

impl PlanArea<'_> {
    /// Returns the planned places for this part of the way from the shortest to the longest route.
    fn places_at(&self, part: f64, moment: &PlanMoment) -> Vec<EarthVector> {
        let mut places = self.range.places_at(part).collect::<Vec<_>>();
        let glider = moment.place.into();
        places[0] = self.points[0].move_in_front(places[0], self.previous, glider, places[1]);
        places
    }

    /// Returns the time in seconds from the glider through these places.
    fn time(&self, places: &[EarthVector], moment: &PlanMoment) -> f64 {
        let glider = EarthVector::from(moment.place);
        let way = std::iter::once(glider).chain(places.iter().copied());
        moment.prediction.time(self.plan.legs(way))
    }

    /// Returns the places for this moment.
    fn planned_places(&self, moment: &PlanMoment) -> Vec<EarthVector> {
        let part = search(1., SEARCH_STEPS, |part| {
            self.time(&self.places_at(part, moment), moment) <= moment.available_seconds
        });
        self.places_at(part, moment)
    }

    /// Returns the places for this moment when they give a longer task distance than the `best` reached place.
    fn places_farther_than(
        &self,
        best: EarthVector,
        moment: &PlanMoment,
    ) -> Option<Vec<EarthVector>> {
        // A shorter step would only show the error of the edge in `EqualDistance::in_front_of()`.
        const PART: f64 = 1e-2;
        // The way to a place far behind the glider becomes shorter at first. Without these parts, the condition changes only
        // once.
        let part = search(1., SEARCH_STEPS, |part| {
            let places = self.places_at(part, moment);
            self.is_reached(&places, best) || {
                let seconds = self.time(&places, moment);
                let time_after = || self.time(&self.places_at(part + PART, moment), moment);
                seconds <= moment.available_seconds || time_after() < seconds
            }
        });
        let places = self.places_at(part, moment);
        // The search ends up to some meters from the place that it searches.
        let is_in_time = self.time(&places, moment) <= moment.available_seconds + 1.;
        // An area without a zone has no nearer place than its center.
        let is_possible = is_in_time || self.points[0].zone.is_none();
        (is_possible && !self.is_reached(&places, best)).then_some(places)
    }

    /// Returns the `best` reached place and the later places for this moment. The routes begin at the best place, because
    /// the glider does not fly over the place of the entry any more.
    fn places_over(&self, best: EarthVector, moment: &PlanMoment) -> Vec<EarthVector> {
        let points = &self.points[1..];
        let later = Range {
            points,
            shortest: shortest_route(points, best),
            longest: longest_route(points, best),
        };
        let places_at = |part| {
            let places = std::iter::once(best).chain(later.places_at(part));
            places.collect::<Vec<_>>()
        };
        places_at(search(1., SEARCH_STEPS, |part| {
            self.time(&places_at(part), moment) <= moment.available_seconds
        }))
    }

    /// Whether the way over the `best` reached place in the next area is at least as long as the way over the target there.
    fn is_reached(&self, targets: &[EarthVector], best: EarthVector) -> bool {
        let task_distance =
            |place: EarthVector| self.previous.distance(place) + place.distance(targets[1]);
        task_distance(best) >= task_distance(targets[0])
    }
}

impl<'a> Range<'a> {
    /// The shortest route begins at the glider, because the glider can be far beside the direct way. In the next area, it goes
    /// through the place of the entry. The planned place would otherwise move away from a glider in the area.
    fn new(points: &'a [PlanPoint], inputs: &PlanInputs) -> Self {
        // An area without a zone has only one place.
        let entry = inputs.entry.filter(|_| points[0].zone.is_some());
        let shortest = match entry.map(EarthVector::from) {
            Some(entry) => {
                let later = shortest_route(&points[1..], entry);
                std::iter::once(entry).chain(later).collect()
            }
            None => shortest_route(points, inputs.now.place.into()),
        };
        Self {
            points,
            shortest,
            longest: longest_route(points, inputs.previous.into()),
        }
    }

    /// Returns the places at this part of the way from the shortest (0) to the longest route (1).
    fn places_at(&self, part: f64) -> impl Iterator<Item = EarthVector> {
        let places = self.shortest.iter().zip(&self.longest).zip(self.points);
        places.map(move |((shortest, longest), point)| point.between(*shortest, *longest, part))
    }
}

impl PlanPoint {
    fn new(course: &Course, index: usize) -> Option<Self> {
        // The plan must not move a manual target, so it counts as the only place of its area.
        let is_automatic = course.manual_target(index).is_none();
        let zone = course.area(index).filter(|_| is_automatic).cloned();
        let edges = zone.as_ref().map(PlacedZone::edges).unwrap_or_default();
        // An area without an outer limit has no longest way, so only one place of it counts.
        let zone = zone.filter(|_| !edges.is_empty());
        let place = course.target_without_plan(index)?;
        let edges = if zone.is_some() {
            edges
        } else {
            vec![vec![place]]
        };
        let edge_place = |place: LatLon| EdgePlace {
            place: place.into(),
            shortest: 0.,
            longest: 0.,
        };
        let edges = edges.into_iter();
        let edges = edges.map(|edge| edge.into_iter().map(edge_place).collect());
        Some(Self {
            zone,
            center: course.centers[index]?.into(),
            place,
            edges: edges.collect(),
        })
    }

    /// Sets the ways of all places through the `later` points, which have their ways already.
    fn measure_ways_to(&mut self, later: &[Self], finish_reduction: f64) {
        for from in self.edges.iter_mut().flatten() {
            // Returns the shortest and the longest way that goes directly to the point at `index`.
            let ways_to = |index: usize| {
                let is_finish = index + 1 == later.len();
                let reduction = if is_finish { finish_reduction } else { 0. };
                let (mut shortest, mut longest) = (f64::INFINITY, 0_f64);
                for to in later[index].edges.iter().flatten() {
                    let leg = (from.place.distance(to.place) - reduction).max(0.);
                    shortest = shortest.min(leg + to.shortest);
                    longest = longest.max(leg + to.longest);
                }
                (shortest, longest)
            };
            // The shortest way needs no detour in the areas that already contain the place.
            let around = later.iter().take_while(|it| it.contains(from.place));
            let around = around.count();
            let (shortest, longest) = ways_to(0);
            let shortest = if around > 0 {
                ways_to(around).0
            } else {
                shortest
            };
            (from.shortest, from.longest) = (shortest, longest);
        }
    }

    fn contains(&self, place: EarthVector) -> bool {
        let zone = self.zone.as_ref();
        zone.is_some_and(|zone| {
            let [east, north] = self.center.offset_to(place);
            let distance = Length::from_meters(self.center.distance(place));
            zone.contains_at(distance, Angle::from_radians(east.atan2(north)))
        })
    }

    /// Returns the place at a fraction of the way between two places of this point. In the hole of a ring, the place moves to
    /// the side, up to the nearer edge of the hole.
    fn between(&self, from: EarthVector, to: EarthVector, fraction: f64) -> EarthVector {
        let place = from.between(to, fraction);
        let Some(radius) = self.zone.as_ref().and_then(PlacedZone::hole_radius) else {
            return place;
        };
        // The place must be in the zone also with a rounding error.
        let radius = radius.as_meters() + 1.;
        let from_center = self.center.offset_to(place);
        if from_center[0].hypot(from_center[1]) >= radius || self.contains(place) {
            return place;
        }
        let way = from.offset_to(to);
        let [east, north] = way.map(|part| part / way[0].hypot(way[1]));
        let along = from_center[0] * east + from_center[1] * north;
        let to_right = from_center[0] * north - from_center[1] * east;
        let half_width = (radius * radius - along * along).sqrt();
        let mut shifts = [half_width - to_right, -half_width - to_right];
        shifts.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
        let places = shifts.map(|shift| place.offset([shift * north, -shift * east]));
        // A sector can have only one of the two sides.
        let inside = places.into_iter().find(|place| self.contains(*place));
        inside.unwrap_or(place)
    }

    /// Returns the place of this point on the shortest route that comes from the place `from`.
    ///
    /// On the direct way through an area, each place gives the same distance. The leg to the area thus counts 1 % more, so
    /// that the route turns at the first place. The target would otherwise jump from edge to edge, because the places on
    /// the edge are not exactly on the direct way. This makes the route longer by some meters.
    fn nearest_place(&self, from: EarthVector) -> EarthVector {
        if self.contains(from) {
            return from;
        }
        let way = |it: &EdgePlace| 1.01 * from.distance(it.place) + it.shortest;
        let mut nearest = (f64::INFINITY, from);
        for edge in &self.edges {
            let count = edge.len();
            let ways = edge.iter().map(way).collect::<Vec<_>>();
            for (index, place) in edge.iter().enumerate() {
                let neighbors = [(index + 1) % count, (index + count - 1) % count];
                if neighbors.iter().any(|it| ways[*it] < ways[index]) {
                    continue;
                }
                // A place beside this one can be much nearer to a glider directly before the edge.
                for neighbor in neighbors {
                    const PART: f64 = 1e-3;
                    let place_at = |part| place.between(&edge[neighbor], part);
                    let way_at = |part| way(&place_at(part));
                    let part = search(1., EDGE_STEPS, |part| way_at(part + PART) < way_at(part));
                    if way_at(part) < nearest.0 {
                        nearest = (way_at(part), place_at(part).place);
                    }
                }
            }
        }
        nearest.1
    }

    /// Returns the place of this point on the longest route that comes from the place `from`.
    ///
    /// Along an arc and along a side, the way is close to a parabola between the places. This does not apply to the corner of
    /// a sector.
    fn farthest_place(&self, from: EarthVector) -> EarthVector {
        let way = |it: &EdgePlace| from.distance(it.place) + it.longest;
        let ways = self.edges.iter().flat_map(|edge| {
            let ways = edge.iter().map(way).enumerate();
            ways.map(move |(index, way)| (edge, index, way))
        });
        let farthest = ways.max_by(|a, b| a.2.total_cmp(&b.2));
        let (edge, index, _) = farthest.expect("each point should have a place");
        let count = edge.len();
        // The farthest place with the two places before and after it
        let near: [_; 5] =
            std::array::from_fn(|step| &edge[(index + count * 2 + step - 2) % count]);
        let ways = near.map(way);
        let curvature = |at: usize| ways[at - 1] - 2. * ways[at] + ways[at + 1];
        let is_corner = curvature(2) < 3. * f64::min(curvature(1), curvature(3));
        if is_corner || curvature(2) >= 0. {
            return near[2].place;
        }
        let shift = (ways[1] - ways[3]) / (2. * curvature(2));
        let neighbor = if shift < 0. { near[1] } else { near[3] };
        near[2].place.between(neighbor.place, shift.abs())
    }

    /// Moves the target `place` of this area in front of the glider, see [`EqualDistance::in_front_of()`]. The task distance
    /// from the `previous` place over the target to the `following` one stays the same.
    fn move_in_front(
        &self,
        place: EarthVector,
        previous: EarthVector,
        glider: EarthVector,
        following: EarthVector,
    ) -> EarthVector {
        let [previous, glider, following] =
            [previous, glider, following].map(|it| place.offset_to(it));
        let ahead = previous[0].hypot(previous[1]);
        if self.zone.is_none() || ahead <= 0. {
            return place;
        }
        let to_target = previous.map(|part| -part / ahead);
        let to_side = [to_target[1], -to_target[0]];
        let on_map = |offset: [f64; 2]| {
            let way = [offset[0] - previous[0], offset[1] - previous[1]];
            [to_side, to_target].map(|axis| way[0] * axis[0] + way[1] * axis[1])
        };
        let from_map = |[side, way]: [f64; 2]| {
            let part = |axis: usize| side * to_side[axis] + (way - ahead) * to_target[axis];
            place.offset([part(0), part(1)])
        };
        let equal_distance = EqualDistance::new(ahead, on_map(following));
        let is_inside = |place| self.contains(from_map(place));
        from_map(equal_distance.in_front_of(on_map(glider), is_inside))
    }
}

/// Returns the places on the shortest route from this place through all points.
fn shortest_route(points: &[PlanPoint], from: EarthVector) -> Vec<EarthVector> {
    route(points, from, PlanPoint::nearest_place)
}

/// Returns the places on the longest route from this place through all points.
fn longest_route(points: &[PlanPoint], from: EarthVector) -> Vec<EarthVector> {
    route(points, from, PlanPoint::farthest_place)
}

fn route(
    points: &[PlanPoint],
    from: EarthVector,
    place: impl Fn(&PlanPoint, EarthVector) -> EarthVector,
) -> Vec<EarthVector> {
    let places = points.iter().scan(from, |from, point| {
        *from = place(point, *from);
        Some(*from)
    });
    places.collect()
}

/// Returns the positions of the targets in these areas.
///
/// The direct way between two places can leave a sector of more than 180°, and a place on the edge can be a little outside of
/// the area. The nearest place in the area then counts.
fn to_targets(points: &[PlanPoint], places: impl IntoIterator<Item = EarthVector>) -> Vec<LatLon> {
    let places = points.iter().zip(places);
    let targets = places.map(|(point, place)| match &point.zone {
        Some(zone) => zone.nearest_place(place.to_lat_lon()),
        None => point.place,
    });
    targets.collect()
}

#[cfg(test)]
mod tests;
