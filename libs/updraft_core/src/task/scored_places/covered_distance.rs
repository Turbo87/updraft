//! The covered distance of an AAT in flight.

use super::super::progress::{Course, Fixes, position_at};
use super::super::{HOUR, TaskTime};
use super::{Candidate, INTERPOLATED, Search, distance_to_area, track_candidates};
use crate::UtcInstant;
use std::collections::{HashMap, VecDeque};
use updraft_geo::LatLon;
use updraft_units::Length;

/// How much of an AAT the glider covered since the start. [`Self::update()`] adds new fixes to an earlier value.
///
/// This is the distance of the contest rules for a flight without a finish, but for the present position and not for
/// the best one. It is the sum of two parts:
///
/// - The way from the [origin](Course::origin()) through the areas to a place in a reached one. This part is 0 when the
///   second part begins at the origin.
/// - The covered part of the way from this place to the next area that is not skipped. This is the distance between the
///   place and the nearest place of the next area, minus the distance between the glider and this nearest place, but
///   not below 0. The nearest place is the one that is nearest to the glider. After the last area, the center of the
///   finish takes its role.
///
/// The places that make the sum longest count, and the first part can end in each reached area. Directly after the entry
/// into an area, a way that ends in the area before is often longer, because the glider has only places near the edge.
///
/// A skipped area counts as in [`scored_route()`](super::scored_route()): the places in the reached areas do not
/// depend on it. In the second part, its place is the best or the closest one between the last of these places and now.
#[derive(Debug)]
pub struct CoveredDistance {
    legs: Vec<Leg>,
    /// The search in the areas that are not skipped. Each [stage](Search::stages) is the begin of the leg with the same
    /// index.
    search: Search,
    /// The way to each node of [`Self::search`], with the places in the skipped areas after the node before.
    ways: Vec<Way>,
    /// The times of the start and of the areas that the glider reached until the last used fix.
    reached: Vec<Option<TaskTime>>,
    /// The number of used fixes, with those before the start.
    fix_count: usize,
    /// The covered distances at the start and at each used fix with their times. Without a start, they begin at the first
    /// fix. In front of the last [`HOUR`], there is only the latest one.
    recent: VecDeque<(UtcInstant, Length)>,
}

/// The length of a way, and the places in the skipped areas of its last [`Leg`].
#[derive(Debug, Default)]
struct Way {
    meters: f64,
    skipped: Vec<LatLon>,
}

/// The way between two points that are not skipped, with only skipped areas between them.
#[derive(Debug)]
struct Leg {
    /// The index of the task point at the begin.
    begin: usize,
    /// The index of the task point at the end.
    end: usize,
    /// The indexes and the centers of the skipped areas.
    skipped: Vec<(usize, LatLon)>,
    /// The candidates for the skipped areas since the start in the order of [`Search::add()`], with the stage of their
    /// area in [`Detour::search`].
    candidates: Vec<(usize, Candidate)>,
    /// The searches in the skipped areas, by the index of the node at which the way over this leg begins.
    detours: HashMap<usize, Detour>,
}

/// The search in the skipped areas of a [`Leg`] after one place at its begin.
#[derive(Debug)]
struct Detour {
    search: Search,
    /// The number of used [candidates](Leg::candidates), with those before the place at the begin.
    candidate_count: usize,
}

impl CoveredDistance {
    /// Returns the distance at the start. The parameters are those of [`Self::update()`].
    fn new(
        course: &Course,
        reached: &[Option<TaskTime>],
        next: usize,
        fixes: &Fixes,
    ) -> Option<Self> {
        let start = match reached.first()? {
            Some(start) => start.utc(),
            None => fixes.first()?.fix.utc,
        };
        let start_place = position_at(fixes, start)?;
        let origin = course.origin(reached[0].map(|_| start_place))?;
        let mut legs = Vec::new();
        let mut centers = Vec::new();
        let mut begin = 0;
        for end in leg_ends(reached, next) {
            let skipped = (begin + 1..end).map(|area| Some((area, course.centers[area]?)));
            legs.push(Leg {
                begin,
                end,
                skipped: skipped.collect::<Option<_>>()?,
                candidates: Vec::new(),
                detours: HashMap::new(),
            });
            centers.push(course.centers[end]?);
            begin = end;
        }
        // The finish is not an area.
        centers.pop();
        let mut search = Search::new(origin, &centers);
        search.nodes[0].place.utc = start;
        let mut covered = Self {
            legs,
            search,
            ways: vec![Way::default()],
            reached: reached_until(reached, start),
            fix_count: fixes.partition_point(|it| it.fix.utc < start),
            recent: VecDeque::new(),
        };
        covered.push_distance(course, reached, fixes, start_place, start)?;
        Some(covered)
    }

    /// Returns the distances until the last of these fixes. `reached` has the times of the
    /// [reached points](crate::TaskProgress::reached), and `next` is the index of the next point. `None` without a
    /// fix, and when a point has no position.
    ///
    /// Without a start, the way begins at the center of the start. For a skipped area, all fixes then count, and in a
    /// reached area only those from the first reached area on.
    ///
    /// Only the fixes after those of `previous` are new. When the skipped areas or the reached points until its last fix
    /// changed, for example after a late selection, the calculation begins again. `previous` must be of the
    /// same course and the same recording.
    pub fn update(
        previous: Option<Self>,
        course: &Course,
        reached: &[Option<TaskTime>],
        next: usize,
        fixes: &Fixes,
    ) -> Option<Self> {
        let continued = previous.filter(|it| it.continues_with(reached, next, fixes));
        let mut covered = match continued {
            Some(covered) if covered.fix_count == fixes.len() => return Some(covered),
            Some(covered) => covered,
            None => Self::new(course, reached, next, fixes)?,
        };
        let last = fixes.last()?.fix.utc;
        let hour_ago = last.saturating_sub(HOUR);
        for index in covered.fix_count..fixes.len() {
            covered.add_fix(course, reached, fixes, index);
            let is_recent = fixes.get(index + 1).is_none_or(|it| it.fix.utc > hour_ago);
            if is_recent {
                let fix = fixes[index].fix;
                covered.push_distance(course, reached, fixes, fix.position, fix.utc)?;
            }
        }
        while let Some((utc, _)) = covered.recent.get(1)
            && *utc <= hour_ago
        {
            covered.recent.pop_front();
        }
        covered.fix_count = fixes.len();
        covered.reached = reached_until(reached, last);
        Some(covered)
    }

    /// Returns the distance at the last used fix.
    pub fn last(&self) -> Length {
        let last = self.recent.back();
        last.expect("the start should have a distance").1
    }

    /// Returns by how much the distance grew since the last fix that is not later than `utc`. It is negative when the
    /// distance became shorter. `utc` must be in the last [`HOUR`] and not before the start.
    ///
    /// The earlier distance uses the skipped areas and the times of the reached points of [`Self::update()`].
    pub fn since(&self, utc: UtcInstant) -> Length {
        let later = self.recent.partition_point(|(it, _)| *it <= utc);
        let (_, earlier) = self.recent[later.saturating_sub(1)];
        self.last() - earlier
    }

    /// Returns the place that counts before the area at `area` when the way goes on to `target`: the origin, or the best
    /// place in the last reached area before. The area itself can be a skipped one that the pilot selected again.
    pub fn place_before(&self, area: usize, target: LatLon) -> Option<LatLon> {
        let leg = self.legs.iter().rposition(|leg| leg.begin < area)?;
        Some(self.longest_way_over(leg, target)?.1.position)
    }

    /// Returns the place that the glider reached in the area at `area` and that gives the longest task distance when the
    /// way goes on to the `following` place, with its time.
    pub fn reached_place(&self, area: usize, following: LatLon) -> Option<(LatLon, UtcInstant)> {
        let leg = self.legs.iter().position(|leg| leg.begin == area)?;
        let (_, place) = self.longest_way_over(leg, following)?;
        Some((place.position, place.utc))
    }

    /// Returns the [`Self::reached_place()`] when the way over it is at least as long as the way over `target`.
    pub fn reached_place_beyond(
        &self,
        area: usize,
        target: LatLon,
        following: LatLon,
    ) -> Option<LatLon> {
        let leg = self.legs.iter().position(|leg| leg.begin == area)?;
        let (way, best) = self.longest_way_over(leg, following)?;
        let (way_to_target, _) = self.longest_way_over(leg.checked_sub(1)?, target)?;
        let way_over_target = way_to_target + target.distance(following).as_meters();
        (way >= way_over_target).then_some(best.position)
    }

    /// Returns the places that count before the point at `next` when the way goes on to `target`: the origin, and one place
    /// for each area. When the target is a place that the glider reached in this area, only earlier places count.
    ///
    /// The course and the fixes are those of [`Self::update()`].
    pub fn places_before(
        &mut self,
        course: &Course,
        fixes: &Fixes,
        next: usize,
        target: LatLon,
    ) -> Option<Vec<LatLon>> {
        let nodes = &self.search.nodes;
        // The way to the finish ends where the distances of the task end, so that the places stay the same at the finish.
        let to_target = |place: LatLon| course.shorten_way_to(next, place.distance(target));
        let (last, skipped) = if let Some(node) = self.node_at(next, target) {
            (nodes[node].previous?, self.ways[node].skipped.clone())
        } else {
            let leg = self.legs.iter().rposition(|leg| leg.begin < next)?;
            let (_, node) = self.search.stages[leg].longest_way(nodes, to_target)?;
            let begin = (node, &nodes[node].place);
            let skipped = self.legs[leg].skipped_before(course, fixes, begin, next, to_target);
            (node, skipped)
        };
        let mut places = Vec::new();
        for node in self.search.nodes_to(last).into_iter().rev() {
            places.extend_from_slice(&self.ways[node].skipped);
            places.push(self.search.nodes[node].place.position);
        }
        places.extend(skipped);
        Some(places)
    }

    /// Returns the index of the node of a kept place in the area at `area`.
    fn node_at(&self, area: usize, place: LatLon) -> Option<usize> {
        let stage = self.legs.iter().position(|leg| leg.begin == area)?;
        let nodes = &self.search.nodes;
        let corners = self.search.stages[stage].corners();
        let corners = corners.filter(|index| nodes[*index].place.position == place);
        corners.max_by(|a, b| nodes[*a].way.total_cmp(&nodes[*b].way))
    }

    /// Returns the length in meters of the longest way over the begin of the leg at this index to this place, and the
    /// place at the begin.
    fn longest_way_over(&self, leg: usize, to: LatLon) -> Option<(f64, &Candidate)> {
        let nodes = &self.search.nodes;
        let (way, node) = self.search.stages[leg].longest_way_to(nodes, to)?;
        Some((way, &nodes[node].place))
    }

    /// Whether [`Self::update()`] only needs the fixes after the last used one.
    fn continues_with(&self, reached: &[Option<TaskTime>], next: usize, fixes: &Fixes) -> bool {
        let ends = self.legs.iter().map(|leg| leg.end);
        let last_fix = self.fix_count.checked_sub(1).and_then(|it| fixes.get(it));
        // A new start is later than the last used fix, but the way begins again there.
        self.reached.first() == reached.first()
            && ends.eq(leg_ends(reached, next))
            && last_fix.is_some_and(|it| self.reached == reached_until(reached, it.fix.utc))
    }

    /// Uses the track to the fix at `index`.
    fn add_fix(
        &mut self,
        course: &Course,
        reached: &[Option<TaskTime>],
        fixes: &Fixes,
        index: usize,
    ) {
        let start = self.search.nodes[0].place.utc;
        // Without a start, a place in an area counts only from the first reached area on.
        let points = reached.split_last().map_or(&[][..], |(_, points)| points);
        let first_reached = points.iter().flatten().next();
        let mut places = Vec::new();
        for (stage, leg) in self.legs.iter_mut().enumerate() {
            leg.add_fix(course, fixes, index, start);
            // The first leg begins at the start, which has only one place.
            if stage > 0 {
                let zone = course.zones[leg.begin].as_ref();
                let candidates = track_candidates(zone, fixes, index, |_| None);
                places.extend(candidates.into_iter().map(|place| (stage, place)));
            }
        }
        places.retain(|(_, place)| first_reached.is_some_and(|it| place.utc >= it.utc()));
        places.sort_by_key(|(stage, place)| (place.utc, *stage));
        for (stage, place) in places {
            let Some(previous) = self.search.add(stage, place) else {
                continue;
            };
            let to_place = |from: LatLon| from.distance(place.position);
            let begin = (previous, &self.search.nodes[previous].place);
            let leg = &mut self.legs[stage - 1];
            let mut way = leg.longest_way(course, fixes, begin, place.utc, to_place);
            way.meters += self.ways[previous].meters;
            self.ways.push(way);
        }
    }

    /// Adds the distance for this place and time of the glider to [`Self::recent`]. The search must have all fixes until
    /// this time, and none after it. `None` when a point has no position.
    fn push_distance(
        &mut self,
        course: &Course,
        reached: &[Option<TaskTime>],
        fixes: &Fixes,
        glider: LatLon,
        utc: UtcInstant,
    ) -> Option<()> {
        let mut longest = 0.;
        for (stage, leg) in self.search.stages.iter().zip(&mut self.legs) {
            if reached[leg.begin].is_none_or(|time| time.utc() > utc) {
                continue;
            }
            let area = course.zones[leg.end].as_ref();
            let area = area.filter(|_| leg.end + 1 < course.zones.len());
            let nearest = match area {
                Some(zone) => zone.nearest_place(glider),
                None => course.centers[leg.end]?,
            };
            let rest = glider.distance(nearest);
            let covered_part = |from: LatLon| {
                let part = from.distance(nearest) - rest;
                Length::from_meters(part.as_meters().max(0.))
            };

            let nodes = &self.search.nodes;
            let to_nearest = stage.longest_way_to(nodes, nearest);
            let to_glider = to_nearest.map(|(way, node)| (way - rest.as_meters(), node));
            // This is the longest way when the covered part is 0.
            let to_place = stage.longest_way(nodes, |_| Length::ZERO);
            let ways = to_glider.into_iter().chain(to_place);
            // A reached area has no place when the glider was in it only before the places in the area before it.
            let Some((_, node)) = ways.max_by(|a, b| a.0.total_cmp(&b.0)) else {
                continue;
            };
            let begin = (node, &nodes[node].place);
            let part = leg.longest_way(course, fixes, begin, utc, covered_part);
            longest = f64::max(longest, self.ways[node].meters + part.meters);
        }
        self.recent.push_back((utc, Length::from_meters(longest)));
        Some(())
    }
}

impl Leg {
    /// Adds the [candidates](Self::candidates) on the track to the fix at `index`. Those before the `start` do not count.
    fn add_fix(&mut self, course: &Course, fixes: &Fixes, index: usize, start: UtcInstant) {
        let first = self.candidates.len();
        for (stage, &(area, center)) in (1..).zip(&self.skipped) {
            let zone = course.zones[area].as_ref();
            let deviation = |position| Some(distance_to_area(zone, center, position));
            let candidates = track_candidates(zone, fixes, index, deviation).into_iter();
            let candidates = candidates.filter(|place| place.utc >= start);
            let candidates = candidates.map(|place| (stage, place));
            self.candidates.extend(candidates);
        }
        self.candidates[first..].sort_by_key(|(stage, place)| (place.utc, *stage));
    }

    /// Returns the way over this leg through the best places in the skipped areas until `utc`. `begin` is the place at the
    /// begin with the index of its node, and `to_end` returns the length of the way from the last place to the end.
    ///
    /// The search only goes forward, so `utc` must not be before that of an earlier call with the same node.
    fn longest_way(
        &mut self,
        course: &Course,
        fixes: &Fixes,
        begin: (usize, &Candidate),
        utc: UtcInstant,
        to_end: impl Fn(LatLon) -> Length,
    ) -> Way {
        if self.skipped.is_empty() {
            return Way {
                meters: to_end(begin.1.position).as_meters(),
                skipped: Vec::new(),
            };
        }
        let search = self.search_from(course, fixes, begin, utc);
        let longest = search.longest_way(to_end);
        let (meters, node) = longest.expect("each skipped area should have the place at the begin");
        let places = search.places_to(node).into_iter();
        Way {
            meters,
            skipped: places.map(|place| place.position).collect(),
        }
    }

    /// Returns the best places in the skipped areas before the point at `next`, which can be a skipped one too. `to_next`
    /// returns the length of the way from the last place to this point. The other parameters are those of
    /// [`Self::longest_way()`].
    fn skipped_before(
        &mut self,
        course: &Course,
        fixes: &Fixes,
        begin: (usize, &Candidate),
        next: usize,
        to_next: impl Fn(LatLon) -> Length,
    ) -> Vec<LatLon> {
        let count = self.skipped.partition_point(|(area, _)| *area < next);
        let Some(last) = fixes.last().filter(|_| count > 0) else {
            return Vec::new();
        };
        let search = self.search_from(course, fixes, begin, last.fix.utc);
        let longest = search.stages[count].longest_way(&search.nodes, to_next);
        let places = longest.map_or_else(Vec::new, |(_, node)| search.places_to(node));
        places.into_iter().map(|place| place.position).collect()
    }

    /// Returns the search in the skipped areas after the place `begin` until `utc`, see [`Self::longest_way()`].
    fn search_from(
        &mut self,
        course: &Course,
        fixes: &Fixes,
        (node, begin): (usize, &Candidate),
        utc: UtcInstant,
    ) -> &Search {
        let detour = self.detours.entry(node).or_insert_with(|| {
            let centers: Vec<_> = self.skipped.iter().map(|(_, center)| *center).collect();
            let mut search = Search::new(begin.position, &centers);
            // The way can begin at the center of the start, but the glider was at another place.
            let position = position_at(fixes, begin.utc).unwrap_or(begin.position);
            for (stage, &(area, center)) in (1..).zip(&self.skipped) {
                let distance = distance_to_area(course.zones[area].as_ref(), center, position);
                let place = Candidate {
                    position,
                    utc: begin.utc,
                    deviation: distance.max(INTERPOLATED),
                };
                search.add(stage, place);
            }
            let is_before = |(_, place): &(usize, Candidate)| place.utc < begin.utc;
            Detour {
                search,
                candidate_count: self.candidates.partition_point(is_before),
            }
        });
        let candidates = &self.candidates[detour.candidate_count..];
        for &(stage, place) in candidates.iter().take_while(|(_, it)| it.utc <= utc) {
            detour.search.add(stage, place);
            detour.candidate_count += 1;
        }
        &detour.search
    }
}

/// Returns the indexes of the points after the start that are not skipped.
///
/// A reached finish does not make the areas before it skipped ones. The pilot can select one of them after a finish that
/// was too early, and the finish stays reached until the glider is in this area.
fn leg_ends(reached: &[Option<TaskTime>], next: usize) -> impl Iterator<Item = usize> {
    let finish = reached.len() - 1;
    let last_area = reached[..finish].iter().rposition(Option::is_some);
    let last = last_area.max(Some(next));
    (1..reached.len()).filter(move |index| reached[*index].is_some() || Some(*index) >= last)
}

/// Returns the times of the start and of the areas without those after `utc`.
fn reached_until(reached: &[Option<TaskTime>], utc: UtcInstant) -> Vec<Option<TaskTime>> {
    let points = reached.split_last().map_or(&[][..], |(_, points)| points);
    let is_past = |time: &TaskTime| time.utc() <= utc;
    points.iter().map(|time| time.filter(is_past)).collect()
}
