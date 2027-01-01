//! The rule that gives the next point and the reached points of a task.

use super::placed_zone::{PlacedZone, position};
use super::{RuleSet, Task, TaskAction, TaskPoint, TaskTime};
use crate::UtcInstant;
use crate::climb::Velocity;
use crate::position_jump::AcceptedFix;
use std::time::Duration;
use updraft_geo::LatLon;
use updraft_units::{Angle, Length, MslAltitude, Speed};

/// The scoring takes the average ground speed from this time before the start to this time after it (SWO 2026,
/// section 7.3.4).
const START_SPEED_MARGIN: Duration = Duration::from_secs(8);

pub type Fixes = [AcceptedFix<PositionReport>];

/// The position, the altitude, the wind, and the UTC of a recorded fix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PositionReport {
    pub position: LatLon,
    /// See [`Sample::altitude_msl`](crate::Sample::altitude_msl). Always `None` at the center of a task point.
    pub altitude: Option<MslAltitude>,
    /// The last known wind at this time, or 0 before the first measurement and at the center of a task point.
    pub wind: Velocity,
    pub utc: UtcInstant,
}

/// A manual target farther than this outside of its area has no effect. A rounding error can put a target at the edge a
/// little outside.
const MAXIMUM_TARGET_DEVIATION: Length = Length::from_meters(1.);

/// The values of a task that change only with its points, its rules, and its manual targets.
#[derive(Debug, Default)]
pub struct Course {
    /// The zone of each point, from [`PlacedZone::of_task()`].
    pub zones: Vec<Option<PlacedZone>>,
    /// The center of each point.
    pub centers: Vec<Option<LatLon>>,
    /// The distance and the initial bearing of the leg after each point except the finish. The last leg goes to
    /// the center of the finish.
    legs: Vec<(Length, Angle)>,
    /// Whether the turnpoints are the areas of an AAT.
    has_areas: bool,
    /// See [`Self::distance_to_finish()`].
    distances_to_finish: Vec<Length>,
    /// See [`Zone::distance_reduction()`](super::Zone::distance_reduction).
    pub finish_reduction: Length,
    /// The center of the first point after the start when [`Self::distance_from_start()`] begins at the place
    /// of the start. `None` when it begins at the center.
    point_after_start: Option<LatLon>,
    /// See [`Self::manual_target()`].
    manual_targets: Vec<Option<LatLon>>,
}

impl Course {
    pub fn of_task(task: &Task) -> Self {
        let points = &task.points[..];
        let finish_zone = task.point_zones().last();
        let finish_reduction = finish_zone.map_or(Length::ZERO, |zone| zone.distance_reduction());
        // The scoring measures the way from the center of a start line, and of the start of a DMSt task.
        let has_start_line = task.point_zones().next().is_some_and(|zone| zone.line);
        let counts_from_center = has_start_line || task.rules.rule_set == RuleSet::Dmst;
        let second = points.get(1).filter(|_| !counts_from_center);
        let legs: Vec<_> = points.windows(2).map(leg).collect();
        let distances = (points.len() >= 2).then(|| distances_to_finish(&legs, finish_reduction));
        let mut course = Self {
            zones: PlacedZone::of_task(task),
            centers: points.iter().map(position).collect(),
            has_areas: task.rules.rule_set == RuleSet::Aat,
            distances_to_finish: distances.unwrap_or_default(),
            legs,
            finish_reduction,
            point_after_start: second.and_then(position),
            manual_targets: Vec::new(),
        };
        course.set_manual_targets(task);
        course
    }

    /// Replaces the manual targets with those of `task`, which must have the points and the rules of
    /// [`Self::of_task()`].
    pub fn set_manual_targets(&mut self, task: &Task) {
        let points = task.points.iter().enumerate();
        let targets = points.map(|(index, point)| {
            let target = task.manual_targets.iter().find(|it| it.id == point.id)?;
            let place = target.position.into();
            let deviation = self.area(index)?.distance(place);
            (deviation <= MAXIMUM_TARGET_DEVIATION).then_some(place)
        });
        self.manual_targets = targets.collect();
    }

    /// Sets the [manual target](Self::manual_target()) of the area at `index`, and returns the one before. The place must
    /// be in the area.
    pub fn replace_manual_target(&mut self, index: usize, place: Option<LatLon>) -> Option<LatLon> {
        std::mem::replace(&mut self.manual_targets[index], place)
    }

    /// Returns the length of the legs from the center of the point at `index` to the finish. `None` for a task
    /// with fewer than two points.
    ///
    /// The legs go between the centers of the points, but the last one can end at the edge of the finish.
    pub fn distance_to_finish(&self, index: usize) -> Option<Length> {
        self.distances_to_finish.get(index).copied()
    }

    /// Returns the distance and the initial bearing of each leg from the center of the point at `index` to the
    /// center of the finish. `None` as for [`Self::distance_to_finish()`].
    pub fn legs_to_finish(&self, index: usize) -> Option<&[(Length, Angle)]> {
        self.distance_to_finish(index)?;
        self.legs.get(index..)
    }

    /// Returns the length of a way over the center of the point at `index` to the finish. `to_center` is the
    /// length of its first part, which ends at this center. `None` as for [`Self::distance_to_finish()`].
    pub fn distance_through(&self, index: usize, to_center: Length) -> Option<Length> {
        let to_point = self.shorten_way_to(index, to_center);
        Some(to_point + self.distance_to_finish(index)?)
    }

    /// Returns the length of a way of consecutive legs, whose first one ends at the point at `index`. The last leg ends
    /// where [`Self::distance_to_finish()`] ends when its point is the finish.
    pub fn length_of_legs(
        &self,
        index: usize,
        legs: impl IntoIterator<Item = (Length, Angle)>,
    ) -> Length {
        let legs = (index..).zip(legs);
        legs.fold(Length::ZERO, |way, (index, (leg, _))| {
            way + self.shorten_way_to(index, leg)
        })
    }

    /// Returns the length of a way that ends where [`Self::distance_to_finish()`] ends when the point at `index`
    /// is the finish. Each other way ends at the center of its point and keeps the length `to_center`.
    pub fn shorten_way_to(&self, index: usize, to_center: Length) -> Length {
        if self.is_finish(index) {
            shorten(to_center, self.finish_reduction)
        } else {
            to_center
        }
    }

    /// Returns the length of the way from a start at this place over all points to the finish. `None` as for
    /// [`Self::distance_to_finish()`].
    ///
    /// The way begins at the center of the start when the start has a line, and in a DMSt task. The place does
    /// not count then.
    fn distance_from_start(&self, place: LatLon) -> Option<Length> {
        match self.point_after_start {
            Some(center) => self.distance_through(1, place.distance(center)),
            None => self.distance_to_finish(0),
        }
    }

    /// Returns where the way of [`Self::distance_from_start()`] begins for a start at `place`. This is the center of
    /// the start when the place does not count, and without a start. `None` when the center has no position.
    pub fn origin(&self, place: Option<LatLon>) -> Option<LatLon> {
        let place = place.filter(|_| self.point_after_start.is_some());
        place.or(*self.centers.first()?)
    }

    /// Returns the center of the point at `index`, or for an area its [default target](PlacedZone::default_target()).
    pub fn default_target(&self, index: usize) -> Option<LatLon> {
        let area = self.area(index);
        area.map_or(self.centers[index], |area| Some(area.default_target()))
    }

    /// Returns the target of the area at `index` that the pilot moved. `None` for an automatic target, also when the
    /// manual one is outside of the area, and for each other point.
    pub fn manual_target(&self, index: usize) -> Option<LatLon> {
        self.manual_targets[index]
    }

    /// Returns the place of the point at `index` on the route ahead when there is no time plan. This is the
    /// [manual target](Self::manual_target()), or the [default one](Self::default_target()).
    pub fn target_without_plan(&self, index: usize) -> Option<LatLon> {
        let manual = self.manual_target(index);
        manual.or_else(|| self.default_target(index))
    }

    /// Returns the zone of the point at `index` when it is an area. `None` also for an area without a zone, see
    /// [`PlacedZone::of_task()`].
    pub fn area(&self, index: usize) -> Option<&PlacedZone> {
        self.zones[index].as_ref().filter(|_| self.is_area(index))
    }

    pub fn is_area(&self, index: usize) -> bool {
        self.has_areas && index > 0 && !self.is_finish(index)
    }

    fn is_finish(&self, index: usize) -> bool {
        index + 1 == self.zones.len()
    }
}

/// Returns the distance and the initial bearing between two points. The distance is 0 when a point has no
/// position.
fn leg(points: &[TaskPoint]) -> (Length, Angle) {
    match (position(&points[0]), position(&points[1])) {
        (Some(from), Some(to)) => from.distance_bearing(to),
        _ => (Length::ZERO, Angle::ZERO),
    }
}

/// Returns [`Course::distance_to_finish()`] for each point.
fn distances_to_finish(legs: &[(Length, Angle)], finish_reduction: Length) -> Vec<Length> {
    let mut distances = vec![Length::ZERO; legs.len() + 1];
    for (index, &(mut leg, _)) in legs.iter().enumerate().rev() {
        if index + 1 == legs.len() {
            leg = shorten(leg, finish_reduction);
        }
        distances[index] = distances[index + 1] + leg;
    }
    distances
}

/// Returns `way` without its last part, but not less than 0.
fn shorten(way: Length, last_part: Length) -> Length {
    Length::from_meters((way - last_part).as_meters().max(0.))
}

/// The next point and the reached points of a task.
///
/// The start stays the next point until the pilot accepts it or selects another point.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    attempt: Attempt,
    /// The last start since the start became the next point. Always `None` when another point is the next
    /// one.
    detected_start: Option<DetectedStart>,
}

/// A start that the pilot did not accept yet.
#[derive(Clone, Debug, PartialEq)]
pub struct DetectedStart {
    /// The progress when the pilot accepts this start. The start is always reached.
    attempt: Attempt,
    /// Whether the glider is back in front of the line or in the start zone.
    pub is_undone: bool,
}

impl DetectedStart {
    fn new(course: &Course, place: LatLon, time: TaskTime) -> Self {
        let mut attempt = Attempt::new(course.zones.len());
        attempt.start(course, place, time);
        Self {
            attempt,
            is_undone: false,
        }
    }

    pub fn time(&self) -> TaskTime {
        self.attempt.reached[0].expect("a detected start should have a time")
    }

    pub fn utc(&self) -> UtcInstant {
        self.time().utc()
    }

    pub fn accept_action(&self) -> TaskAction {
        TaskAction::AcceptStart { utc: self.utc() }
    }
}

impl Progress {
    /// Returns the progress of a task with `count` points before the first fix.
    pub fn new(count: usize) -> Self {
        let next = (count >= 2).then_some(0);
        let attempt = Attempt {
            next,
            ..Attempt::new(count)
        };
        Self {
            attempt,
            detected_start: None,
        }
    }

    /// Returns the progress after these fixes and after all actions of the pilot.
    ///
    /// The app gets the same result when it calls [`Self::accept_start()`], [`Self::select()`], and
    /// [`Self::advance()`] at the time of each event. See [`TaskAction::is_before_track()`] for the order.
    pub fn derive(course: &Course, task: &Task, fixes: &Fixes) -> Self {
        let mut progress = Self::new(task.points.len());
        let mut actions = &task.actions[..];
        for (index, to) in fixes.iter().enumerate().skip(1) {
            let from = fixes[index - 1].fix;
            // An action never applies after a later one.
            let is_due = |action: &TaskAction| action.is_before_track(from.utc, to.fix.utc);
            if let Some(last) = actions.iter().rposition(is_due) {
                let (due, later) = actions.split_at(last + 1);
                progress.apply(due, task, course, &fixes[..index]);
                actions = later;
            }
            progress.advance(course, &fixes[..=index]);
        }
        progress.apply(actions, task, course, fixes);
        progress
    }

    /// Returns the index of the next point. `None` after the finish, and with fewer than two points.
    pub fn next(&self) -> Option<usize> {
        self.attempt.next
    }

    /// See [`TaskProgress::reached`](super::TaskProgress::reached).
    pub fn reached(&self) -> &[Option<TaskTime>] {
        &self.attempt.reached
    }

    /// Returns the way from the start without the `remaining` distance to the finish, but not less than 0.
    /// `None` without a start.
    pub fn covered_distance(&self, remaining: Length) -> Option<Length> {
        Some(shorten(self.attempt.distance_from_start?, remaining))
    }

    /// Returns by how much the way to the finish became shorter since `utc`. It is negative when the way became
    /// longer. `None` without a next point.
    ///
    /// `remaining` is the present distance from the glider to the finish, and `fixes` are those of
    /// [`Self::derive()`]. The way at `utc` goes through the points that the glider passed since then. A skipped
    /// point counts with the place at which the glider was closest to it, because the glider did not fly the legs
    /// to and from its center.
    pub fn covered_since(
        &self,
        utc: UtcInstant,
        course: &Course,
        fixes: &Fixes,
        remaining: Length,
    ) -> Option<Length> {
        let next = self.next()?;
        let mut place = position_at(fixes, utc)?;
        let mut to_last_passed = Length::ZERO;
        for passed in self.attempt.passed_points().filter(|it| it.utc > utc) {
            to_last_passed += place.distance(passed.position);
            place = passed.position;
        }
        let to_finish = course.distance_through(next, place.distance(course.centers[next]?))?;
        Some(to_last_passed + to_finish - remaining)
    }

    /// Returns the last start since the start became the next point.
    pub fn detected_start(&self) -> Option<&DetectedStart> {
        self.detected_start.as_ref()
    }

    fn apply(&mut self, actions: &[TaskAction], task: &Task, course: &Course, fixes: &Fixes) {
        for action in actions {
            match action {
                TaskAction::AcceptStart { utc } => self.accept_start(*utc, course, fixes),
                TaskAction::Select(selection) => {
                    let Some((entry, index)) = selection.find(&task.points) else {
                        continue;
                    };
                    // The point that follows a removed one can be behind the glider. After the removal of a
                    // selected start, the pilot still wants to begin again at the new one.
                    let is_behind = entry > 0 && index > 0 && self.reached()[index].is_some();
                    if !is_behind {
                        self.select(index, Some(selection.utc), course, fixes);
                    }
                }
            }
        }
    }

    /// Begins the task again with the last start, and makes the first point after the start the next one.
    ///
    /// After an edit, there can be no start any more. The next start then counts at once. `utc` is the time of the
    /// start that the pilot accepted.
    pub fn accept_start(&mut self, utc: UtcInstant, course: &Course, fixes: &Fixes) {
        if self.next() != Some(0) {
            return;
        }
        self.attempt = match self.detected_start.take() {
            Some(start) => start.attempt,
            None => {
                let mut attempt = Attempt::new(self.reached().len());
                attempt.select(1, Some(utc), course, fixes);
                attempt
            }
        };
    }

    /// Makes the point at `index` the next one after these fixes, see [`Attempt::select()`].
    ///
    /// When the glider goes on from the start in this way, the last start counts as accepted.
    pub fn select(
        &mut self,
        index: usize,
        utc: Option<UtcInstant>,
        course: &Course,
        fixes: &Fixes,
    ) {
        if index > 0
            && let Some(start) = &self.detected_start
        {
            self.accept_start(start.utc(), course, fixes);
        }
        self.attempt.select(index, utc, course, fixes);
    }

    /// Adds the start or the points that the glider reaches between the last two of these fixes. The track over a
    /// position jump does not count.
    ///
    /// While the start is the next point, each start replaces the earlier one, and the reached points stay.
    pub fn advance(&mut self, course: &Course, fixes: &Fixes) {
        let [.., from, to] = fixes else {
            return;
        };
        if to.follows_jump {
            return;
        }
        if self.next() != Some(0) {
            self.attempt.advance(course, fixes, None);
            return;
        }
        let (from, to) = (from.fix, to.fix);
        let Some(zone) = &course.zones[0] else {
            return;
        };
        let fraction = zone.last_start(from.position, to.position);
        if let Some(fraction) = fraction {
            let place = place_between(from, to, fraction);
            let time = time_between(from, to, fraction);
            self.detected_start = Some(DetectedStart::new(course, place, time));
        }
        if let Some(start) = &mut self.detected_start {
            start.attempt.advance(course, fixes, fraction);
            start.is_undone |= zone.undoes_start(from.position, to.position);
        }
    }
}

/// One attempt to fly the task, which begins with a start.
///
/// The glider can reach only the next point. A start is an exception, see [`Self::start_counts()`], and so is the point
/// after a reached area, see [`Self::go_on()`].
#[derive(Clone, Debug, Default, PartialEq)]
struct Attempt {
    next: Option<usize>,
    reached: Vec<Option<TaskTime>>,
    /// The length of the way from the start of this attempt to the finish, see
    /// [`Course::distance_from_start()`]. `None` without a start.
    distance_from_start: Option<Length>,
    /// The points from the start to the last reached one before the next point, see [`Self::passed_points()`].
    /// The start is not one of them.
    passed: Vec<PositionReport>,
    /// The skipped points between the last reached point and the next one.
    skipped: Vec<SkippedPoint>,
    /// Whether the pilot went back to a reached area before another reached point, and the glider was not in this
    /// area since then.
    is_returning: bool,
    /// When the glider last came back to a reached area that the pilot selected again.
    returned_at: Option<TaskTime>,
}

/// A point that the pilot skipped, with the places of the flight that come closest to it and to the skipped points
/// directly before it.
///
/// The places have the smallest possible sum of distances to their points, in the order of the flight. They
/// follow only from the flight. The time at which the pilot skips the point thus does not matter.
#[derive(Clone, Debug, PartialEq)]
struct SkippedPoint {
    center: LatLon,
    /// One fix for each of the skipped points up to this one.
    places: Vec<PositionReport>,
    /// The sum of the distances between [`Self::places`] and their points in meters. Infinite without a fix.
    deviation: f64,
}

impl SkippedPoint {
    fn new(center: LatLon) -> Self {
        Self {
            center,
            places: Vec::new(),
            deviation: f64::INFINITY,
        }
    }
}

impl Attempt {
    /// Returns an attempt without a start at a task with `count` points. The first point after the start is
    /// the next one.
    fn new(count: usize) -> Self {
        Self {
            next: (count >= 2).then_some(1),
            reached: vec![None; count],
            distance_from_start: None,
            passed: Vec::new(),
            skipped: Vec::new(),
            is_returning: false,
            returned_at: None,
        }
    }

    /// Makes the point at `index` the next one after these fixes. A task with fewer than two points has no
    /// next point.
    ///
    /// The glider can have reached the finish or an area before the pilot selects it, see
    /// [`Self::late_finish()`] and [`first_visit()`]. Without a reached point before the area, or without an entry
    /// on a track, the area counts from now on when the glider is in it. This can change the later points and the
    /// finish, see [`Self::reach()`].
    ///
    /// `utc` is the time of the selection, see [`TaskSelection::utc`](super::TaskSelection::utc). It is `None`
    /// without a fix, and later than `fixes` while a possible position jump holds back the last ones.
    fn select(&mut self, index: usize, utc: Option<UtcInstant>, course: &Course, fixes: &Fixes) {
        self.next = (self.reached.len() >= 2).then_some(index);
        self.find_passed_points(index, course, fixes);
        if course.is_finish(index) && self.reached[index].is_none() {
            self.reached[index] = self.late_finish(course, fixes);
        }
        let is_area = course.is_area(index);
        if is_area
            && self.reached[index].is_none()
            && let Some(previous) = self.last_reached_before(index)
            && let Some(time) = first_visit(course, index, previous, fixes)
        {
            self.reach(course, index, time, fixes);
        }
        let has_later_point = self.reached[index + 1..].iter().any(Option::is_some);
        self.is_returning = is_area && self.reached[index].is_some() && has_later_point;
        if is_area
            && (self.is_returning || self.reached[index].is_none())
            && let (Some(zone), Some(last), Some(utc)) = (&course.zones[index], fixes.last(), utc)
            && zone.contains(last.fix.position)
        {
            let unix_milliseconds = utc.unix_milliseconds();
            self.reach(course, index, TaskTime { unix_milliseconds }, fixes);
        }
    }

    /// Returns the points between the start and the next point in their order, with the times at which the glider
    /// passed them. A reached point has its center, and a skipped one has the place of the glider that
    /// [`SkippedPoint`] describes.
    fn passed_points(&self) -> impl Iterator<Item = &PositionReport> {
        let skipped = self.skipped.last().map(|last| &last.places);
        self.passed.iter().chain(skipped.into_iter().flatten())
    }

    /// Finds the [passed points](Self::passed_points) before the point at `next` in all fixes of the attempt.
    fn find_passed_points(&mut self, next: usize, course: &Course, fixes: &Fixes) {
        self.passed.clear();
        self.skipped.clear();
        let start = self.reached[0].map(TaskTime::utc);
        let mut fixes = &fixes[fixes.partition_point(|it| Some(it.fix.utc) <= start)..];
        for index in 1..next {
            if let Some(time) = self.reached[index] {
                let count = fixes.partition_point(|it| it.fix.utc <= time.utc());
                let (before, after) = fixes.split_at(count);
                before.iter().for_each(|it| self.observe_skipped(it.fix));
                fixes = after;
                self.pass(course, index, time);
            } else {
                let skipped = course.centers[index].map(SkippedPoint::new);
                self.skipped.extend(skipped);
            }
        }
        fixes.iter().for_each(|it| self.observe_skipped(it.fix));
    }

    /// Moves the skipped points and the reached point after them to [`Self::passed`].
    fn pass(&mut self, course: &Course, index: usize, time: TaskTime) {
        let places = self.skipped.pop().map(|last| last.places);
        self.skipped.clear();
        self.passed.extend(places.unwrap_or_default());
        if let Some(position) = course.centers[index] {
            self.passed.push(PositionReport {
                position,
                altitude: None,
                wind: Velocity::default(),
                utc: time.utc(),
            });
        }
    }

    /// Uses a fix for the skipped points before the next one when it is a better place than the earlier fixes.
    fn observe_skipped(&mut self, fix: PositionReport) {
        for index in 0..self.skipped.len() {
            let (previous, following) = self.skipped.split_at_mut(index);
            let (skipped, previous) = (&mut following[0], previous.last());
            // The exact distance is too slow for all fixes of a flight, and its difference does not matter here.
            let distance = fix.position.haversine_distance(skipped.center).as_meters();
            let deviation = previous.map_or(0., |it| it.deviation) + distance;
            if deviation < skipped.deviation {
                let previous = previous.map_or(&[][..], |it| &it.places);
                skipped.places = [previous, &[fix]].concat();
                skipped.deviation = deviation;
            }
        }
    }

    /// Returns the time of a finish that the pilot selects too late, or `None` when the glider must still
    /// reach it.
    ///
    /// This is the last crossing of a finish line, or the last entry into another zone if the glider is
    /// still in it. It must be after the start and not before the last reached point. When the glider did
    /// not leave the zone since this point, both count at the same moment, but not when this is the start.
    ///
    /// A crossing of a finish line before [`Self::returned_at`] does not count. Otherwise, the finish that the
    /// return removed would count again. In another zone, it counts again only when the glider did not leave the
    /// zone. The pilot can thus correct a wrong selection.
    fn late_finish(&self, course: &Course, fixes: &Fixes) -> Option<TaskTime> {
        let zone = course.zones.last()?.as_ref()?;
        let last_reached = self.reached.iter().rposition(Option::is_some)?;
        let is_line = matches!(zone, PlacedZone::Line(_));
        let returned_at = self.returned_at.filter(|_| is_line);
        let reached_at = self.reached[last_reached].max(returned_at)?;
        if !is_line && !zone.contains(fixes.last()?.fix.position) {
            return None;
        }
        let mut arrival = None;
        for track in fixes.windows(2).rev() {
            let (from, to) = (track[0].fix, track[1].fix);
            if arrival.is_some() || to.utc.unix_milliseconds() < reached_at.unix_milliseconds {
                break;
            }
            if !track[1].follows_jump {
                let fraction = zone.last_arrival(from.position, to.position);
                arrival = fraction.map(|fraction| time_between(from, to, fraction));
            } else if !is_line {
                // The glider did not enter the zone on a track.
                return None;
            }
        }
        let is_start = last_reached == 0;
        let earliest = reached_at.unix_milliseconds + i64::from(is_start);
        let arrival = arrival.filter(|time| time.unix_milliseconds >= earliest);
        arrival.or((!is_line && !is_start).then_some(reached_at))
    }

    /// Adds the points that the glider reaches between the last two of these fixes. `start` is the place of the
    /// start that begins this attempt on this track.
    ///
    /// When the glider reaches a point while it is already in the zone of the following one, both count at
    /// the same moment. An area counts in this way also after a start that is not directly before it. Only after an
    /// area, the glider must first leave the following zone, because the pilot decides how long to stay in the area.
    fn advance(&mut self, course: &Course, fixes: &Fixes, start: Option<f64>) {
        let ([start_zone, _, ..], [.., from, to]) = (&course.zones[..], fixes) else {
            return;
        };
        let (from, to) = (from.fix, to.fix);
        let track = [from, to].map(|fix| fix.position);
        let mut last = start.map(|fraction| (fraction, 0));
        loop {
            let after = last.map(|(fraction, _)| fraction);
            let start_zone = start_zone.as_ref().filter(|_| self.start_counts());
            let start = start_zone.and_then(|it| it.start(track[0], track[1], after));
            let (fraction, index) = match (start, self.next_arrival(course, track, last)) {
                (Some(start), Some((arrival, _))) if start < arrival => (start, 0),
                (_, Some(arrival)) => arrival,
                (Some(start), None) => (start, 0),
                (None, None) => break,
            };
            last = Some((fraction, index));
            let time = time_between(from, to, fraction);
            if index == 0 {
                self.start(course, place_between(from, to, fraction), time);
            } else {
                if self.next == Some(index) {
                    self.reach(course, index, time, fixes);
                } else {
                    self.go_on(course, index, time, fixes);
                }
                self.pass(course, index, time);
            }
        }
        self.observe_skipped(to);
    }

    /// Returns where the glider reaches the next point on the track between two positions, as a fraction of the
    /// track, and the index of this point. When the next point is a reached area, this is the point after it.
    ///
    /// After the pilot went back to a reached area, this is the arrival at this area. `last` has the same values of
    /// the previous event on this track.
    fn next_arrival(
        &self,
        course: &Course,
        [from, to]: [LatLon; 2],
        last: Option<(f64, usize)>,
    ) -> Option<(f64, usize)> {
        let next = self.next?;
        let zone = course.zones[next].as_ref()?;
        let after = last.map(|(fraction, _)| fraction);
        if self.is_returning {
            // After a position jump, the glider can be in the area without an entry.
            let after = after.unwrap_or(0.);
            return Some((zone.arrival(from, to, Some(after))?, next));
        }
        if self.reached[next].is_some() {
            if course.is_area(next) {
                let following = next + 1;
                let zone = course.zones[following].as_ref()?;
                return Some((zone.entry(from, to, after)?, following));
            }
            if course.is_finish(next) {
                return None;
            }
        }
        let fraction = zone.arrival(from, to, after)?;
        // A start also counts when the pilot already selected a later point.
        let is_following = last.is_some_and(|(_, index)| index + 1 == next) || course.is_area(next);
        let is_entry = Some(fraction) > after;
        (is_following || is_entry).then_some((fraction, next))
    }

    /// Whether a new start replaces the earlier one.
    ///
    /// This is so until the glider reaches another point. Later starts are chance crossings, which must not
    /// delete the progress. Without an earlier start, a start counts until the finish, because the points
    /// before it are not valid.
    fn start_counts(&self) -> bool {
        let has_other_point = self.reached[1..].iter().any(Option::is_some);
        let is_finished = matches!(self.reached[..], [.., Some(_)]);
        let is_first = self.reached[0].is_none() && !is_finished;
        !has_other_point || is_first
    }

    /// Returns the time of the last reached point before the one at `index`.
    fn last_reached_before(&self, index: usize) -> Option<TaskTime> {
        self.reached[..index].iter().flatten().next_back().copied()
    }

    /// Begins this attempt at a place, without reached points after the start.
    fn start(&mut self, course: &Course, place: LatLon, time: TaskTime) {
        self.distance_from_start = course.distance_from_start(place);
        self.passed.clear();
        // The points before the next one are no longer reached.
        let skipped = (1..self.next.unwrap_or(1)).filter_map(|index| course.centers[index]);
        self.skipped = skipped.map(SkippedPoint::new).collect();
        self.is_returning = false;
        self.reached.fill(None);
        self.reached[0] = Some(time);
    }

    /// Makes the point at `index` the next one when the glider enters its zone at `time` after a reached area.
    ///
    /// The point is then reached. An area has the same time as after a selection by the pilot, see [`first_visit()`].
    /// The glider can have been in it before this entry.
    fn go_on(&mut self, course: &Course, index: usize, time: TaskTime, fixes: &Fixes) {
        self.next = Some(index);
        if self.reached[index].is_none() {
            let previous = self.last_reached_before(index);
            let visit = previous.and_then(|previous| first_visit(course, index, previous, fixes));
            self.reach(course, index, visit.unwrap_or(time), fixes);
        }
    }

    /// Marks a point as reached. The following point becomes the next one. An area stays the next point, because
    /// the pilot decides how far to fly into it.
    ///
    /// The times stay in the order of the points. A later point is no longer reached when its time is before that of
    /// the last reached point in front of it. When it is an area, it counts again if the glider was in it after this
    /// time.
    ///
    /// When the glider comes back to a reached area, this area and the later ones keep their times. Only the finish is
    /// no longer reached, because the glider flies on. A chance flight through the finish thus does not end the task
    /// for good.
    fn reach(&mut self, course: &Course, index: usize, time: TaskTime, fixes: &Fixes) {
        if course.is_area(index) && self.reached[index].is_some() {
            let finish = self.reached.len() - 1;
            self.reached[finish] = None;
            self.is_returning = false;
            self.returned_at = Some(time);
            return;
        }
        // A selection has the time of the last fix, which can be held back and wrong. The next track then begins
        // before it.
        let time = time.max(self.last_reached_before(index).unwrap_or(time));
        self.reached[index] = Some(time);
        let mut previous = time;
        for later in index + 1..self.reached.len() {
            if self.reached[later].is_some_and(|reached| reached < previous) {
                self.reached[later] = first_visit(course, later, previous, fixes);
            }
            previous = self.reached[later].unwrap_or(previous);
        }
        if self.next == Some(index) && !course.is_area(index) {
            self.next = (!course.is_finish(index)).then_some(index + 1);
        }
    }
}

/// Returns when the glider was in the area at `index` for the first time after it reached the `previous` point. This is
/// the time of the previous point when the glider was already in the area. `None` without such a visit, and for a point
/// that is not an area.
///
/// A visit that begins with a position jump has no entry and does not count, unless the glider reached the previous
/// point during this visit.
fn first_visit(
    course: &Course,
    index: usize,
    previous: TaskTime,
    fixes: &Fixes,
) -> Option<TaskTime> {
    if !course.is_area(index) {
        return None;
    }
    let zone = course.zones[index].as_ref()?;
    let first_track = fixes.partition_point(|it| it.fix.utc < previous.utc());
    let tracks = fixes[first_track.saturating_sub(1)..].windows(2);
    let mut tracks = tracks.filter(|track| !track[1].follows_jump);
    tracks.find_map(|track| {
        let (from, to) = (track[0].fix, track[1].fix);
        let is_first = from.utc <= previous.utc();
        let mut visits = zone.visits(from.position, to.position).into_iter();
        visits.find_map(|visit| {
            let time = |fraction| time_between(from, to, fraction);
            // `previous` is a rounded time. The exact time of the exit that starts the task can thus be after it.
            let ends_later = visit.exit.is_none_or(|exit| time(exit) > previous);
            let entry = visit.entry.map(time);
            let counts = ends_later && (is_first || entry.is_some());
            entry.max(Some(previous)).filter(|_| counts)
        })
    })
}

/// Returns the place of the glider at `utc`, between two of these fixes or at the last one. `None` before the first
/// fix.
pub fn position_at(fixes: &Fixes, utc: UtcInstant) -> Option<LatLon> {
    let (from, to, fraction) = track_at(fixes, utc)?;
    Some(place_between(from, to, fraction))
}

/// Returns the altitude of the glider at `utc`, between two of these fixes or at the last one. `None` before the
/// first fix, and when one of the two fixes has no altitude.
pub fn altitude_at(fixes: &Fixes, utc: UtcInstant) -> Option<MslAltitude> {
    let (from, to, fraction) = track_at(fixes, utc)?;
    let [from, to] = [from.altitude?, to.altitude?].map(MslAltitude::into_inner);
    Some(MslAltitude::new(from + (to - from) * fraction))
}

/// Returns the average ground speed along the track from [`START_SPEED_MARGIN`] before to [`START_SPEED_MARGIN`]
/// after `utc`. `None` when the fixes do not cover this complete time, and with a position jump in it.
pub fn average_speed_around(fixes: &Fixes, utc: UtcInstant) -> Option<Speed> {
    let begin = utc.saturating_sub(START_SPEED_MARGIN);
    let end = utc.saturating_add(START_SPEED_MARGIN);
    let first = fixes.partition_point(|it| it.fix.utc <= begin);
    // The first fix that is not before the end. Without such a fix, the range below does not exist.
    let last = fixes.partition_point(|it| it.fix.utc < end);
    let follows_jump = fixes.get(first..=last)?.iter().any(|it| it.follows_jump);
    let mut place = position_at(fixes, begin).filter(|_| !follows_jump)?;
    let mut way = Length::ZERO;
    let later_places = fixes[first..last].iter().map(|it| it.fix.position);
    for next in later_places.chain(position_at(fixes, end)) {
        way += place.distance(next);
        place = next;
    }
    Some(way / (2 * START_SPEED_MARGIN))
}

/// Returns the two fixes around `utc` and the fraction of the way between them. At the time of a fix and after the
/// last one, both are the same fix. `None` before the first fix.
fn track_at(fixes: &Fixes, utc: UtcInstant) -> Option<(PositionReport, PositionReport, f64)> {
    let (before, after) = fixes.split_at(fixes.partition_point(|it| it.fix.utc <= utc));
    let from = before.last()?.fix;
    let Some(to) = after.first().filter(|_| from.utc < utc) else {
        return Some((from, from, 0.));
    };
    let [since_from, interval] = [utc, to.fix.utc].map(|it| it.saturating_since(from.utc));
    Some((from, to.fix, since_from.div_duration_f64(interval)))
}

/// Returns the place at a fraction of the way between two fixes.
pub fn place_between(from: PositionReport, to: PositionReport, fraction: f64) -> LatLon {
    let (distance, bearing) = from.position.distance_bearing(to.position);
    from.position.destination(bearing, distance * fraction)
}

/// Returns the time at a fraction of the way between two fixes.
pub fn time_between(from: PositionReport, to: PositionReport, fraction: f64) -> TaskTime {
    let [from, to] = [from, to].map(|fix| fix.utc.unix_milliseconds());
    let since_from = (fraction * (to - from) as f64).round() as i64;
    TaskTime {
        unix_milliseconds: from + since_from,
    }
}
