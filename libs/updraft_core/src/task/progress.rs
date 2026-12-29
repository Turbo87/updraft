//! The rule that gives the next point and the reached points of a task.

use super::placed_zone::{PlacedZone, position};
use super::{RuleSet, Task, TaskAction, TaskPoint, TaskTime};
use crate::UtcInstant;
use crate::position_jump::AcceptedFix;
use updraft_geo::LatLon;
use updraft_units::Length;

type Fixes = [AcceptedFix<PositionReport>];

/// The position and the UTC of a recorded fix.
#[derive(Clone, Copy, Debug)]
pub struct PositionReport {
    pub position: LatLon,
    pub utc: UtcInstant,
}

/// The values of a task that change only with its points and rules.
#[derive(Debug, Default)]
pub struct Course {
    /// The zone of each point, from [`PlacedZone::of_task()`].
    zones: Vec<Option<PlacedZone>>,
    /// Whether the turnpoints are the areas of an AAT.
    has_areas: bool,
    /// See [`Self::distance_to_finish()`].
    distances_to_finish: Vec<Length>,
    /// See [`Zone::distance_reduction()`](super::Zone::distance_reduction).
    finish_reduction: Length,
    /// The center of the first point after the start when [`Self::distance_from_start()`] begins at the place
    /// of the start. `None` when it begins at the center.
    point_after_start: Option<LatLon>,
}

impl Course {
    pub fn of_task(task: &Task) -> Self {
        let has_areas = task.rules.rule_set == RuleSet::Aat;
        let has_distances = !has_areas && task.points.len() >= 2;
        let points = if has_distances { &task.points[..] } else { &[] };
        let finish_zone = task.point_zones().last();
        let finish_reduction = finish_zone.map_or(Length::ZERO, |zone| zone.distance_reduction());
        // The scoring measures the way from the center of a start line, and of the start of a DMSt task.
        let has_start_line = task.point_zones().next().is_some_and(|zone| zone.line);
        let counts_from_center = has_start_line || task.rules.rule_set == RuleSet::Dmst;
        let second = points.get(1).filter(|_| !counts_from_center);
        Self {
            zones: PlacedZone::of_task(task),
            has_areas,
            distances_to_finish: distances_to_finish(points, finish_reduction),
            finish_reduction,
            point_after_start: second.and_then(position),
        }
    }

    /// Returns the length of the legs from the center of the point at `index` to the finish. `None` for an
    /// AAT and for a task with fewer than two points.
    ///
    /// The legs go between the centers of the points, but the last one can end at the edge of the finish.
    pub fn distance_to_finish(&self, index: usize) -> Option<Length> {
        self.distances_to_finish.get(index).copied()
    }

    /// Returns the length of a way over the center of the point at `index` to the finish. `to_center` is the
    /// length of its first part, which ends at this center. `None` as for [`Self::distance_to_finish()`].
    pub fn distance_through(&self, index: usize, to_center: Length) -> Option<Length> {
        let to_point = if self.is_finish(index) {
            shorten(to_center, self.finish_reduction)
        } else {
            to_center
        };
        Some(to_point + self.distance_to_finish(index)?)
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

    fn is_area(&self, index: usize) -> bool {
        self.has_areas && index > 0 && !self.is_finish(index)
    }

    fn is_finish(&self, index: usize) -> bool {
        index + 1 == self.zones.len()
    }
}

/// Returns [`Course::distance_to_finish()`] for each point.
fn distances_to_finish(points: &[TaskPoint], finish_reduction: Length) -> Vec<Length> {
    let mut distances = vec![Length::ZERO; points.len()];
    for index in (1..points.len()).rev() {
        let leg = position(&points[index - 1]).zip(position(&points[index]));
        let mut leg = leg.map_or(Length::ZERO, |(from, to)| from.distance(to));
        if index + 1 == points.len() {
            leg = shorten(leg, finish_reduction);
        }
        distances[index - 1] = distances[index] + leg;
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
        UtcInstant::from_unix_milliseconds(self.time().unix_milliseconds)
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
            if !to.follows_jump {
                progress.advance(course, from, to.fix);
            }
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
    /// `None` without a start and for an AAT.
    pub fn covered_distance(&self, remaining: Length) -> Option<Length> {
        Some(shorten(self.attempt.distance_from_start?, remaining))
    }

    /// Returns the last start since the start became the next point.
    pub fn detected_start(&self) -> Option<&DetectedStart> {
        self.detected_start.as_ref()
    }

    fn apply(&mut self, actions: &[TaskAction], task: &Task, course: &Course, fixes: &Fixes) {
        for action in actions {
            match action {
                TaskAction::AcceptStart { .. } => self.accept_start(course, fixes),
                TaskAction::Select(selection) => {
                    let Some((entry, index)) = selection.find(&task.points) else {
                        continue;
                    };
                    // The point that follows a removed one can be behind the glider. After the removal of a
                    // selected start, the pilot still wants to begin again at the new one.
                    let is_behind = entry > 0 && index > 0 && self.reached()[index].is_some();
                    if !is_behind {
                        self.select(index, course, fixes);
                    }
                }
            }
        }
    }

    /// Begins the task again with the last start, and makes the first point after the start the next one.
    ///
    /// After an edit, there can be no start any more. The next start then counts at once.
    pub fn accept_start(&mut self, course: &Course, fixes: &Fixes) {
        if self.next() != Some(0) {
            return;
        }
        self.attempt = match self.detected_start.take() {
            Some(start) => start.attempt,
            None => {
                let mut attempt = Attempt::new(self.reached().len());
                attempt.select(1, course, fixes);
                attempt
            }
        };
    }

    /// Makes the point at `index` the next one after these fixes, see [`Attempt::select()`].
    ///
    /// When the glider goes on from the start in this way, the last start counts as accepted.
    pub fn select(&mut self, index: usize, course: &Course, fixes: &Fixes) {
        if index > 0 && self.detected_start.is_some() {
            self.accept_start(course, fixes);
        }
        self.attempt.select(index, course, fixes);
    }

    /// Adds the start or the points that the glider reaches between two fixes.
    ///
    /// While the start is the next point, each start replaces the earlier one, and the reached points stay.
    pub fn advance(&mut self, course: &Course, from: PositionReport, to: PositionReport) {
        if self.next() != Some(0) {
            self.attempt.advance(course, from, to, None);
            return;
        }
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
            start.attempt.advance(course, from, to, fraction);
            start.is_undone |= zone.undoes_start(from.position, to.position);
        }
    }
}

/// One attempt to fly the task, which begins with a start.
///
/// The glider can reach only the next point. A start is an exception, see [`Self::start_counts()`].
#[derive(Clone, Debug, Default, PartialEq)]
struct Attempt {
    next: Option<usize>,
    reached: Vec<Option<TaskTime>>,
    /// The length of the way from the start of this attempt to the finish, see
    /// [`Course::distance_from_start()`]. `None` without a start and for an AAT.
    distance_from_start: Option<Length>,
}

impl Attempt {
    /// Returns an attempt without a start at a task with `count` points. The first point after the start is
    /// the next one.
    fn new(count: usize) -> Self {
        Self {
            next: (count >= 2).then_some(1),
            reached: vec![None; count],
            distance_from_start: None,
        }
    }

    /// Makes the point at `index` the next one after these fixes. A task with fewer than two points has no
    /// next point.
    ///
    /// The glider can have reached the finish before the pilot selects it, see [`Self::late_finish()`]. It
    /// reaches an area at once when it is in it, because nothing else advances the next point from the
    /// previous area. Otherwise, this does not change the reached points.
    fn select(&mut self, index: usize, course: &Course, fixes: &Fixes) {
        self.next = (self.reached.len() >= 2).then_some(index);
        if course.is_finish(index) && self.reached[index].is_none() {
            self.reached[index] = self.late_finish(course, fixes);
        }
        if course.is_area(index)
            && !self.keeps_time(course, index)
            && let (Some(zone), Some(last)) = (&course.zones[index], fixes.last())
            && zone.contains(last.fix.position)
        {
            let unix_milliseconds = last.fix.utc.unix_milliseconds();
            self.reach(course, index, TaskTime { unix_milliseconds });
        }
    }

    /// Returns the time of a finish that the pilot selects too late, or `None` when the glider must still
    /// reach it.
    ///
    /// This is the last crossing of a finish line, or the last entry into another zone if the glider is
    /// still in it. It must be after the start and not before the last reached point. When the glider did
    /// not leave the zone since this point, both count at the same moment, but not when this is the start.
    fn late_finish(&self, course: &Course, fixes: &Fixes) -> Option<TaskTime> {
        let zone = course.zones.last()?.as_ref()?;
        let last_reached = self.reached.iter().rposition(Option::is_some)?;
        let reached_at = self.reached[last_reached]?;
        let is_line = matches!(zone, PlacedZone::Line(_));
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

    /// Adds the points that the glider reaches between two fixes. `start` is the place of the start that
    /// begins this attempt on this track.
    ///
    /// When the glider reaches a point while it is already in the zone of the following one, both count at
    /// the same moment. An area counts in this way also after a start that is not directly before it.
    fn advance(
        &mut self,
        course: &Course,
        from: PositionReport,
        to: PositionReport,
        start: Option<f64>,
    ) {
        let [start_zone, _, ..] = &course.zones[..] else {
            return;
        };
        let (from_position, to_position) = (from.position, to.position);
        let mut after = start;
        let mut last_index = start.map(|_| 0);
        loop {
            let start_zone = start_zone.as_ref().filter(|_| self.start_counts());
            let start = start_zone.and_then(|it| it.start(from_position, to_position, after));
            let next = self.next.filter(|next| !self.keeps_time(course, *next));
            let arrival = next.and_then(|next| {
                let zone = course.zones[next].as_ref()?;
                let fraction = zone.arrival(from_position, to_position, after)?;
                // A start also counts when the pilot already selected a later point.
                let is_following = last_index == Some(next - 1) || course.is_area(next);
                let is_entry = Some(fraction) > after;
                (is_following || is_entry).then_some((fraction, next))
            });
            let (fraction, index) = match (start, arrival) {
                (Some(start), Some((arrival, _))) if start < arrival => (start, 0),
                (_, Some(arrival)) => arrival,
                (Some(start), None) => (start, 0),
                (None, None) => return,
            };
            after = Some(fraction);
            last_index = Some(index);
            let time = time_between(from, to, fraction);
            if index == 0 {
                self.start(course, place_between(from, to, fraction), time);
            } else {
                self.reach(course, index, time);
            }
        }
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

    /// Whether the point at `index` is reached and a new entry does not change its time.
    ///
    /// This applies to an area, because it stays the next point while the glider flies in it, and to the
    /// finish. When the glider reached a later point, a new entry into an area counts.
    fn keeps_time(&self, course: &Course, index: usize) -> bool {
        let is_last_reached = self.reached.iter().rposition(Option::is_some) == Some(index);
        is_last_reached && (course.is_area(index) || course.is_finish(index))
    }

    /// Begins this attempt at a place, without reached points after the start.
    fn start(&mut self, course: &Course, place: LatLon, time: TaskTime) {
        self.distance_from_start = course.distance_from_start(place);
        self.reach(course, 0, time);
    }

    /// Marks a point as reached and all later ones as not reached. The following point becomes the next
    /// one. An area stays the next point, because the pilot decides how far to fly into it.
    fn reach(&mut self, course: &Course, index: usize, time: TaskTime) {
        self.reached[index] = Some(time);
        self.reached[index + 1..].fill(None);
        if self.next == Some(index) && !course.is_area(index) {
            self.next = (!course.is_finish(index)).then_some(index + 1);
        }
    }
}

/// Returns the place at a fraction of the way between two fixes.
fn place_between(from: PositionReport, to: PositionReport, fraction: f64) -> LatLon {
    let (distance, bearing) = from.position.distance_bearing(to.position);
    from.position.destination(bearing, distance * fraction)
}

/// Returns the time at a fraction of the way between two fixes.
fn time_between(from: PositionReport, to: PositionReport, fraction: f64) -> TaskTime {
    let [from, to] = [from, to].map(|fix| fix.utc.unix_milliseconds());
    let since_from = (fraction * (to - from) as f64).round() as i64;
    TaskTime {
        unix_milliseconds: from + since_from,
    }
}
