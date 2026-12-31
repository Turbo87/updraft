//! The places in the areas of an AAT that give the longest task distance.
//!
//! One place counts in each area. A scorer selects the fixes that together give the longest distance, in the order
//! of the areas and of the time (FAI Sporting Code Section 3 Annex A, 6.3.2). [`Search`] finds them without a comparison
//! of all fixes.

mod covered_distance;

use super::TaskTime;
use super::placed_zone::PlacedZone;
use super::progress::{Course, Fixes, place_between, position_at, time_between};
use crate::UtcInstant;
pub use covered_distance::CoveredDistance;
use std::ops::RangeInclusive;
use updraft_geo::LatLon;
use updraft_units::Length;

/// The deviation in meters of a place in an area that counts only when the area has no fix, such as a place between two
/// fixes.
const INTERPOLATED: f64 = 0.001;

/// A place of the glider that can count in an area.
#[derive(Clone, Copy, Debug)]
struct Candidate {
    position: LatLon,
    utc: UtcInstant,
    /// The distance from this place to the area in meters. This is 0 for a fix in the area, and [`INTERPOLATED`] for
    /// another place in it.
    ///
    /// The search first makes the sum of the deviations of all areas as small as possible, and then the way as long
    /// as possible.
    deviation: f64,
}

/// The route of a finished AAT through the scored places.
#[derive(Clone, Debug)]
pub struct ScoredRoute {
    /// The [origin](Course::origin()), one place for each area, and the center of the finish.
    pub places: Vec<LatLon>,
    /// The length of the route. It ends where the other distances of the task end.
    pub distance: Length,
}

/// Returns the route of a finished AAT, or `None` before the finish.
///
/// `reached` has the times of the [reached points](super::TaskProgress::reached), and `fixes` are those of the flight
/// recording.
///
/// The places in the reached areas follow only from these areas. An area that is not reached then counts with the best
/// place between them, or with the place at which the glider was closest to the area.
pub fn scored_route(
    course: &Course,
    reached: &[Option<TaskTime>],
    fixes: &Fixes,
) -> Option<ScoredRoute> {
    let [start, areas @ .., finish] = reached else {
        return None;
    };
    let finish = (*finish)?.utc();
    let start_place = start.and_then(|start| position_at(fixes, start.utc()));
    let origin = course.origin(start_place)?;

    let last = reached.len() - 1;
    let end = course.centers[last]?;
    let to_finish = |place: LatLon| course.shorten_way_to(last, place.distance(end));
    // The fixes count from the start on, or from the first reached area without a start. An area can have fixes before
    // its own time after a position jump into it, and they count too.
    let window = reached.iter().flatten().next()?.utc()..=finish;
    let mut scored = reached_places(course, areas, fixes, window, origin, to_finish)?.into_iter();

    let mut distance = Length::ZERO;
    let mut places = vec![origin];
    let mut position = origin;
    // Without a start, the complete flight before the finish counts for the first skipped areas.
    let mut utc = start.map_or(fixes.first()?.fix.utc, TaskTime::utc);
    let mut skipped = Vec::new();
    for (index, time) in reached.iter().enumerate().skip(1) {
        if time.is_none() {
            skipped.push(index);
            continue;
        }
        // There is one place for each reached area, and thus none for the finish.
        let next = scored.next();
        let to_next = |place: LatLon| match next {
            Some(next) => place.distance(next.position),
            None => to_finish(place),
        };
        let window = utc..=next.map_or(finish, |next| next.utc);
        for place in skipped_places(course, &skipped, fixes, window, position, to_next) {
            distance += position.distance(place.position);
            position = place.position;
            places.push(position);
        }
        distance += to_next(position);
        if let Some(next) = next {
            (position, utc) = (next.position, next.utc);
            places.push(position);
        }
        skipped.clear();
    }
    places.push(end);
    Some(ScoredRoute { places, distance })
}

/// Returns the best place in each reached area. `areas` has the times of all areas, and `to_finish` returns the length of
/// the way from a place to the finish.
fn reached_places(
    course: &Course,
    areas: &[Option<TaskTime>],
    fixes: &Fixes,
    window: RangeInclusive<UtcInstant>,
    origin: LatLon,
    to_finish: impl Fn(LatLon) -> Length,
) -> Option<Vec<Candidate>> {
    let mut centers = Vec::new();
    let mut candidates = Vec::new();
    for (index, time) in (1..).zip(areas) {
        let Some(time) = time else {
            continue;
        };
        let zone = course.zones[index].as_ref()?;
        let mut places = candidates_in(Some(zone), fixes, window.clone(), |_| None);
        places.extend(place_at(zone, fixes, time.utc()));
        candidates.push(places);
        centers.push(course.centers[index]?);
    }
    Some(Search::new(origin, &centers).run(&candidates, to_finish))
}

/// Returns the best places for consecutive areas that are not reached. `window` is the time between the scored places
/// before and after them. `origin` is the first of these places, and `to_next` returns the length of the way to the
/// second one.
fn skipped_places(
    course: &Course,
    areas: &[usize],
    fixes: &Fixes,
    window: RangeInclusive<UtcInstant>,
    origin: LatLon,
    to_next: impl Fn(LatLon) -> Length,
) -> Vec<Candidate> {
    let mut centers = Vec::new();
    let mut candidates = Vec::new();
    // The way can begin at the center of the start, but the glider was at another place.
    let first = position_at(fixes, *window.start());
    for &index in areas {
        let Some(center) = course.centers[index] else {
            continue;
        };
        let zone = course.zones[index].as_ref();
        let deviation = |position| distance_to_area(zone, center, position);
        let mut places = candidates_in(zone, fixes, window.clone(), |it| Some(deviation(it)));
        places.extend(first.map(|position| Candidate {
            position,
            utc: *window.start(),
            deviation: deviation(position).max(INTERPOLATED),
        }));
        candidates.push(places);
        centers.push(center);
    }
    Search::new(origin, &centers).run(&candidates, to_next)
}

/// Returns the distance in meters from a position to an area, or to its center when the zone has no direction.
fn distance_to_area(zone: Option<&PlacedZone>, center: LatLon, position: LatLon) -> f64 {
    let distance = match zone {
        Some(zone) => zone.distance(position),
        None => position.distance(center),
    };
    distance.as_meters()
}

/// Returns the [candidates](track_candidates()) for an area in this time.
fn candidates_in(
    zone: Option<&PlacedZone>,
    fixes: &Fixes,
    window: RangeInclusive<UtcInstant>,
    outside: impl Fn(LatLon) -> Option<f64>,
) -> Vec<Candidate> {
    let first = fixes.partition_point(|it| it.fix.utc < *window.start());
    let end = fixes.partition_point(|it| it.fix.utc <= *window.end());
    // The last track can end after the window.
    let tracks = first..fixes.len().min(end + 1);
    let candidates = tracks.flat_map(|index| track_candidates(zone, fixes, index, &outside));
    candidates
        .filter(|candidate| window.contains(&candidate.utc))
        .collect()
}

/// Returns the fix at `index` if it is in the zone, and the places at which the track to this fix enters and leaves the
/// zone. For a fix outside of the zone, `outside` returns the deviation, or `None` when the fix does not count.
///
/// The track over a position jump has no such places, but the fix after the jump counts as each other fix.
fn track_candidates(
    zone: Option<&PlacedZone>,
    fixes: &Fixes,
    index: usize,
    outside: impl Fn(LatLon) -> Option<f64>,
) -> Vec<Candidate> {
    let to = fixes[index];
    let position = to.fix.position;
    let mut candidates = Vec::new();
    let is_inside = if let Some(zone) = zone
        && let Some(from) = index.checked_sub(1)
        && !to.follows_jump
    {
        let (from, to) = (fixes[from].fix, to.fix);
        let visits = zone.visits(from.position, to.position);
        let limits = visits.iter().flat_map(|visit| [visit.entry, visit.exit]);
        candidates.extend(limits.flatten().map(|fraction| Candidate {
            position: place_between(from, to, fraction),
            utc: time_between(from, to, fraction).utc(),
            deviation: INTERPOLATED,
        }));
        visits.last().is_some_and(|last| last.exit.is_none())
    } else {
        zone.is_some_and(|zone| zone.contains(position))
    };
    let deviation = if is_inside {
        Some(0.)
    } else {
        outside(position)
    };
    candidates.extend(deviation.map(|deviation| Candidate {
        position,
        utc: to.fix.utc,
        deviation,
    }));
    candidates
}

/// Returns the place of the glider when it reached an area at `utc`. The times of the reached points are in their
/// order, so these places always give a way through all areas.
///
/// The pilot can select an area while a possible position jump holds back the last fixes. The place is then that of the
/// last fix, because the next fix can be far away.
fn place_at(zone: &PlacedZone, fixes: &Fixes, utc: UtcInstant) -> Option<Candidate> {
    let last = fixes
        .partition_point(|it| it.fix.utc <= utc)
        .checked_sub(1)?;
    let last = fixes[last].fix.position;
    let is_inside = zone.contains(last);
    let position = if is_inside {
        last
    } else {
        position_at(fixes, utc)?
    };
    Some(Candidate {
        position,
        utc,
        deviation: INTERPOLATED,
    })
}

/// Finds the best place in each area, in the order of the areas and of the time.
///
/// The longest way to a place `p` of an area is the maximum of the ways over the places of the area before it, which
/// are earlier than `p`. This does not depend on later places, so one pass in the order of the time is sufficient.
///
/// The search keeps only the places that can become the best one. The distance to another place is a convex function
/// of `p`, and so are the sum and the maximum of such functions. Of all places that can follow the same places, only
/// the corners of the convex hull can thus be the best one. A place begins a new [`Group`] when its longest way goes
/// over a place that the last group does not know, for example after the glider went back to the area before.
#[derive(Debug)]
struct Search {
    /// The origin and all places that were a corner. A later place has a higher index.
    nodes: Vec<Node>,
    /// The origin, followed by the areas.
    stages: Vec<Stage>,
}

/// A place with the longest way to it.
#[derive(Debug)]
struct Node {
    place: Candidate,
    /// The place on the map of [`gnomonic()`] around the center of the area.
    point: [f64; 2],
    /// The length of the way from the origin in meters.
    way: f64,
    /// The index of the node in the area before. The origin has none.
    previous: Option<usize>,
}

/// The kept places of one area.
#[derive(Debug)]
struct Stage {
    center: LatLon,
    /// The sum of the deviations of this area and of those before it. It is the same for all kept places, and
    /// infinite without one.
    deviation: f64,
    groups: Vec<Group>,
    /// The index of the last node that this area got.
    last_node: usize,
}

/// Places of an area whose longest ways all go over a node before [`Self::begin`].
#[derive(Debug)]
struct Group {
    /// The index of the first node of this group. All places of the group are later than the nodes before it, and can
    /// thus follow each of them.
    begin: usize,
    /// The indexes of the nodes on the convex hull, counterclockwise.
    corners: Vec<usize>,
}

impl Search {
    /// Returns a search without places in the areas around these centers.
    fn new(origin: LatLon, centers: &[LatLon]) -> Self {
        let place = Candidate {
            position: origin,
            utc: UtcInstant::from_unix_milliseconds(i64::MIN),
            deviation: 0.,
        };
        let origin_node = Node {
            place,
            point: [0.; 2],
            way: 0.,
            previous: None,
        };
        let origin_stage = Stage {
            center: origin,
            deviation: 0.,
            groups: vec![Group {
                begin: 0,
                corners: vec![0],
            }],
            last_node: 0,
        };
        let stages = centers.iter().map(|&center| Stage {
            center,
            deviation: f64::INFINITY,
            groups: Vec::new(),
            last_node: 0,
        });
        Self {
            nodes: vec![origin_node],
            stages: std::iter::once(origin_stage).chain(stages).collect(),
        }
    }

    /// Returns the best place in each area. `candidates` has the places of each area, and `to_end` returns the length
    /// of the way from a place in the last area to the end. The list is empty when no way goes through all areas.
    fn run(
        mut self,
        candidates: &[Vec<Candidate>],
        to_end: impl Fn(LatLon) -> Length,
    ) -> Vec<Candidate> {
        let mut places: Vec<_> = (1..)
            .zip(candidates)
            .flat_map(|(stage, places)| places.iter().map(move |place| (stage, *place)))
            .collect();
        // One fix can count in two areas that overlap. The earlier area must get it first.
        places.sort_by_key(|(stage, place)| (place.utc, *stage));
        for (stage, place) in places {
            self.add(stage, place);
        }

        let best = self.longest_way(to_end);
        best.map_or_else(Vec::new, |(_, index)| self.places_to(index))
    }

    /// Returns the places on the longest way to the node at `index`. The first one is in the first area, and the last one
    /// is that of the node. The list is empty for the origin.
    fn places_to(&self, index: usize) -> Vec<Candidate> {
        let mut nodes = self.nodes_to(index);
        // The last node is the origin.
        nodes.pop();
        let places = nodes.iter().rev().map(|index| self.nodes[*index].place);
        places.collect()
    }

    /// Returns the indexes of the nodes on the longest way to the node at `index`, from this node back to the origin.
    fn nodes_to(&self, index: usize) -> Vec<usize> {
        let nodes = std::iter::successors(Some(index), |index| self.nodes[*index].previous);
        nodes.collect()
    }

    /// Returns the length in meters of the longest way through all areas to the end, and the index of the node of its
    /// place in the last area. `to_end` returns the length of the way from such a place to the end. `None` when no way
    /// goes through all areas.
    fn longest_way(&self, to_end: impl Fn(LatLon) -> Length) -> Option<(f64, usize)> {
        let last = self.stages.last().expect("the origin should be a stage");
        last.longest_way(&self.nodes, to_end)
    }

    /// Adds a place that is not earlier than the places before it. If the search keeps the place as a new node, this
    /// returns the index of the node before it.
    fn add(&mut self, stage: usize, place: Candidate) -> Option<usize> {
        let Self { nodes, stages } = self;
        let (before, after) = stages.split_at_mut(stage);
        let (before, stage) = (&before[stage - 1], &mut after[0]);
        let deviation = before.deviation + place.deviation;
        if deviation == f64::INFINITY || deviation > stage.deviation {
            return None;
        }
        if deviation < stage.deviation {
            stage.groups.clear();
            stage.deviation = deviation;
        }
        let point = gnomonic(stage.center, place.position);
        // The check of all groups below would also find this group, but it needs the distances.
        let last_group = stage.groups.last();
        if last_group.is_some_and(|it| it.begin > before.last_node && it.contains(point, nodes)) {
            return None;
        }

        let (way, previous) = before.longest_way_to(nodes, place.position)?;
        // All places of such a group can also follow the previous place, so a corner of it is at least as good.
        let mut groups = stage.groups.iter().filter(|it| it.begin > previous);
        if groups.any(|it| it.contains(point, nodes)) {
            return None;
        }
        let index = nodes.len();
        nodes.push(Node {
            place,
            point,
            way,
            previous: Some(previous),
        });
        stage.last_node = index;
        match stage.groups.last_mut() {
            Some(group) if group.begin > previous => group.add(index, nodes),
            _ => stage.groups.push(Group {
                begin: index,
                corners: vec![index],
            }),
        }
        Some(previous)
    }
}

impl Stage {
    fn corners(&self) -> impl Iterator<Item = usize> {
        self.groups
            .iter()
            .flat_map(|group| group.corners.iter().copied())
    }

    /// Returns the length in meters of the longest way over a kept place to an end, and the index of the node of this
    /// place. `to_end` returns the length of the way from a place to the end. `None` without a kept place.
    fn longest_way(
        &self,
        nodes: &[Node],
        to_end: impl Fn(LatLon) -> Length,
    ) -> Option<(f64, usize)> {
        let ways = self.corners().map(|index| {
            let node = &nodes[index];
            (node.way + to_end(node.place.position).as_meters(), index)
        });
        ways.max_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Returns the same as [`Self::longest_way()`] for the direct way to `position`, but faster.
    fn longest_way_to(&self, nodes: &[Node], position: LatLon) -> Option<(f64, usize)> {
        // The distances on a sphere differ from the exact ones by less than 1 %. They are much faster and exclude most
        // of the places.
        let rough_legs = self.corners().map(|index| {
            let leg = nodes[index].place.position.haversine_distance(position);
            (index, leg.as_meters())
        });
        let rough_legs: Vec<_> = rough_legs.collect();
        let shortest_ways = rough_legs
            .iter()
            .map(|(index, leg)| nodes[*index].way + leg * 0.99);
        let longest = shortest_ways.fold(0., f64::max);
        let is_possible = |(index, leg): &(usize, f64)| nodes[*index].way + leg * 1.01 >= longest;
        let ways = rough_legs
            .into_iter()
            .filter(is_possible)
            .map(|(index, _)| {
                let node = &nodes[index];
                let leg = node.place.position.distance(position);
                (node.way + leg.as_meters(), index)
            });
        ways.max_by(|a, b| a.0.total_cmp(&b.0))
    }
}

impl Group {
    /// Whether a point is inside of the hull or on its edge. This is always `false` for fewer than three corners.
    fn contains(&self, point: [f64; 2], nodes: &[Node]) -> bool {
        let next_corners = self.corners.iter().cycle().skip(1);
        let mut edges = self.corners.iter().zip(next_corners);
        let is_left =
            |(from, to): (&usize, &usize)| cross(nodes[*from].point, nodes[*to].point, point) >= 0.;
        self.corners.len() > 2 && edges.all(is_left)
    }

    /// Adds a node and removes all corners that are no longer on the hull. This is Andrew's monotone chain algorithm.
    fn add(&mut self, index: usize, nodes: &[Node]) {
        let point = |index: usize| nodes[index].point;
        let mut sorted = std::mem::take(&mut self.corners);
        sorted.push(index);
        // Of two places at the same position, the earlier one stays, because more places can follow it.
        sorted.sort_by(|&a, &b| {
            let [[ax, ay], [bx, by]] = [point(a), point(b)];
            ax.total_cmp(&bx).then(ay.total_cmp(&by)).then(a.cmp(&b))
        });
        sorted.dedup_by_key(|index| point(*index));
        if sorted.len() < 3 {
            self.corners = sorted;
            return;
        }
        let mut add_half = |indexes: &mut dyn Iterator<Item = usize>| {
            let first = self.corners.len();
            for index in indexes {
                while let [.., from, to] = self.corners[first..]
                    && cross(point(from), point(to), point(index)) <= 0.
                {
                    self.corners.pop();
                }
                self.corners.push(index);
            }
            // The other half begins with this corner.
            self.corners.pop();
        };
        add_half(&mut sorted.iter().copied());
        add_half(&mut sorted.iter().rev().copied());
    }
}

/// Returns a value above 0 when `point` is to the left of the line through `from` and `to`, and below 0 when it is to
/// the right.
fn cross([from_x, from_y]: [f64; 2], [to_x, to_y]: [f64; 2], [x, y]: [f64; 2]) -> f64 {
    (to_x - from_x) * (y - from_y) - (to_y - from_y) * (x - from_x)
}

/// Returns the place of `position` on a map around `center` on which each great circle is a straight line. A convex
/// hull on this map is thus also one on a sphere. The unit is the radius of the sphere.
fn gnomonic(center: LatLon, position: LatLon) -> [f64; 2] {
    let (center_sin, center_cos) = center.latitude().sin_cos();
    let (sin, cos) = position.latitude().sin_cos();
    let (east_sin, east_cos) = (position.longitude() - center.longitude()).sin_cos();
    let depth = center_sin * sin + center_cos * cos * east_cos;
    let north = center_cos * sin - center_sin * cos * east_cos;
    [cos * east_sin / depth, north / depth]
}

#[cfg(test)]
mod tests;
