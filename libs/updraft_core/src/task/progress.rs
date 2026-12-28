//! The rule that gives the next point and the reached points of a task.

use super::placed_zone::PlacedZone;
use super::{RuleSet, Task, TaskAction, TaskTime};
use crate::UtcInstant;
use crate::position_jump::AcceptedFix;
use updraft_geo::LatLon;

type Fixes = [AcceptedFix<PositionReport>];

/// The position and the UTC of a recorded fix.
#[derive(Clone, Copy, Debug)]
pub struct PositionReport {
    pub position: LatLon,
    pub utc: UtcInstant,
}

/// The values of a task that the rule needs for each track.
#[derive(Debug, Default)]
pub struct Course {
    /// The zone of each point, from [`PlacedZone::of_task()`].
    zones: Vec<Option<PlacedZone>>,
    /// Whether the turnpoints are the areas of an AAT.
    has_areas: bool,
}

impl Course {
    pub fn of_task(task: &Task) -> Self {
        Self {
            zones: PlacedZone::of_task(task),
            has_areas: task.rules.rule_set == RuleSet::Aat,
        }
    }

    fn is_area(&self, index: usize) -> bool {
        self.has_areas && index > 0 && !self.is_finish(index)
    }

    fn is_finish(&self, index: usize) -> bool {
        index + 1 == self.zones.len()
    }
}

/// The next point and the reached points of a task.
///
/// The glider can reach only the next point. A start is an exception, see [`Self::start_counts()`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    /// The index of the next point. `None` after the finish, and with fewer than two points.
    pub next: Option<usize>,
    /// See [`TaskProgress::reached`](super::TaskProgress::reached).
    pub reached: Vec<Option<TaskTime>>,
}

impl Progress {
    /// Returns the progress of a task with `count` points before the first fix.
    pub fn new(count: usize) -> Self {
        Self {
            next: (count >= 2).then_some(0),
            reached: vec![None; count],
        }
    }

    /// Returns the progress after these fixes and after all actions of the pilot.
    ///
    /// A selection applies before the first track that ends after its time. The app gets the same result
    /// when it calls [`Self::select()`] and [`Self::advance()`] at the time of each event.
    pub fn derive(course: &Course, task: &Task, fixes: &Fixes) -> Self {
        let mut progress = Self::new(task.points.len());
        let mut actions = task.actions.iter().peekable();
        for (index, to) in fixes.iter().enumerate().skip(1) {
            while let Some(action) = actions.next_if(|it| it.utc() < to.fix.utc) {
                progress.apply(action, task, course, &fixes[..index]);
            }
            if !to.follows_jump {
                progress.advance(course, fixes[index - 1].fix, to.fix);
            }
        }
        for action in actions {
            progress.apply(action, task, course, fixes);
        }
        progress
    }

    fn apply(&mut self, action: &TaskAction, task: &Task, course: &Course, fixes: &Fixes) {
        let TaskAction::Select(selection) = action;
        if let Some((entry, index)) = selection.find(&task.points) {
            // The point that follows a removed one can be behind the glider.
            let is_behind = entry > 0 && self.reached[index].is_some();
            if !is_behind {
                self.select(index, course, fixes);
            }
        }
    }

    /// Makes the point at `index` the next one after these fixes. A task with fewer than two points has no
    /// next point.
    ///
    /// The glider can have reached the finish before the pilot selects it, see [`Self::late_finish()`]. It
    /// reaches an area at once when it is in it, because nothing else advances the next point from the
    /// previous area. Otherwise, this does not change the reached points.
    pub fn select(&mut self, index: usize, course: &Course, fixes: &Fixes) {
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

    /// Adds the points that the glider reaches between two fixes.
    ///
    /// When the glider reaches a point while it is already in the zone of the following one, both count at
    /// the same moment. An area counts in this way also after a start that is not directly before it.
    pub fn advance(&mut self, course: &Course, from: PositionReport, to: PositionReport) {
        let [start_zone, _, ..] = &course.zones[..] else {
            return;
        };
        let (from_position, to_position) = (from.position, to.position);
        let mut after = None;
        let mut last_index = None;
        loop {
            let start_zone = start_zone.as_ref().filter(|_| self.start_counts());
            let start = start_zone.and_then(|it| it.start(from_position, to_position, after));
            let next = self.next.filter(|next| *next > 0);
            let next = next.filter(|next| !self.keeps_time(course, *next));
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
            self.reach(course, index, time_between(from, to, fraction));
        }
    }

    /// Whether a start counts now.
    ///
    /// This is so while the start is the next point, and until the glider reaches another point. Later
    /// starts are chance crossings, which must not delete the progress. Without an earlier start, a start
    /// counts until the finish, because the points before it are not valid.
    fn start_counts(&self) -> bool {
        let has_other_point = self.reached[1..].iter().any(Option::is_some);
        let is_finished = matches!(self.reached[..], [.., Some(_)]);
        let is_first = self.reached[0].is_none() && !is_finished;
        self.next == Some(0) || !has_other_point || is_first
    }

    /// Whether the point at `index` is reached and a new entry does not change its time.
    ///
    /// This applies to an area, because it stays the next point while the glider flies in it, and to the
    /// finish. When the glider reached a later point, a new entry into an area counts.
    fn keeps_time(&self, course: &Course, index: usize) -> bool {
        let is_last_reached = self.reached.iter().rposition(Option::is_some) == Some(index);
        is_last_reached && (course.is_area(index) || course.is_finish(index))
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

/// Returns the time at a fraction of the way between two fixes.
fn time_between(from: PositionReport, to: PositionReport, fraction: f64) -> TaskTime {
    let [from, to] = [from, to].map(|fix| fix.utc.unix_milliseconds());
    let since_from = (fraction * (to - from) as f64).round() as i64;
    TaskTime {
        unix_milliseconds: from + since_from,
    }
}
