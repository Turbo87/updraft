use super::super::progress::{PositionReport, Progress};
use super::super::zone::Zone;
use super::super::{RuleSet, Task, TaskAction, TaskPoint, TaskRules, TaskSelection};
use super::*;
use crate::NavigationTarget;
use crate::position_jump::AcceptedFix;
use approx::assert_abs_diff_eq;
use claims::{assert_ge, assert_some};
use updraft_units::Angle;

/// Random numbers that are the same in each run (`SplitMix64`).
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }

    fn below(&mut self, limit: u64) -> u64 {
        self.next() % limit
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * (self.next() as f64 / u64::MAX as f64)
    }

    /// Returns a random place in a circle.
    fn place(&mut self, center: LatLon, kilometers: f64) -> LatLon {
        let distance = Length::from_kilometers(self.between(0., 1.).sqrt() * kilometers);
        let bearing = Angle::from_degrees(self.between(0., 360.));
        center.destination(bearing, distance)
    }
}

/// A flight with 100 s between two fixes.
struct Flight {
    task: Task,
    course: Course,
    fixes: Vec<AcceptedFix<PositionReport>>,
    reached: Vec<Option<TaskTime>>,
}

impl Flight {
    /// Returns a flight around three areas that can overlap. The glider goes back to earlier areas, and the pilot
    /// selects some points. The last fix is at the finish.
    fn random(random: &mut Random) -> Self {
        let latitudes = [0., 50., -45., 70.];
        let origin = LatLon::from_degrees(latitudes[random.below(4) as usize], 179.8);
        let place = |east: f64, north: f64| {
            let bearing = Angle::from_radians(east.atan2(north));
            origin.destination(bearing, Length::from_kilometers(east.hypot(north)))
        };
        let areas = [(); 3].map(|()| random.place(place(60., 0.), 50.));
        let places = [&[origin][..], &areas, &[place(0., 40.)]].concat();

        let mut points: Vec<_> = (0..)
            .zip(&places)
            .map(|(id, place)| point(id, *place))
            .collect();
        for area in &mut points[1..4] {
            let radius_meters = random.between(5_000., 40_000.);
            area.zone = Some(match random.below(3) {
                0 => Zone {
                    a1_degrees: random.between(20., 150.),
                    ..Zone::cylinder(radius_meters)
                },
                _ => Zone::cylinder(radius_meters),
            });
        }

        let around_line = [place(-1., 0.), place(1., 0.)];
        let mut track = around_line.to_vec();
        for _ in 0..random.below(5) + 3 {
            // Sometimes the glider is at the finish before its turn.
            let center = places[random.below(4) as usize + 1];
            let count = random.below(12) + 1;
            track.extend((0..count).map(|_| random.place(center, 45.)));
        }
        track.push(places[4]);
        let fixes: Vec<_> = (0..)
            .zip(track)
            .map(|(index, position)| AcceptedFix {
                fix: PositionReport {
                    position,
                    altitude: None,
                    wind: Default::default(),
                    utc: utc(index),
                },
                follows_jump: index > 2 && random.below(20) == 0,
            })
            .collect();

        let last = fixes.len() as i64 - 1;
        let start = TaskAction::AcceptStart { utc: utc(1) };
        let mut selections: Vec<_> = (0..random.below(6))
            .map(|_| {
                let index = 1 + random.below(last as u64) as i64;
                (index, 1 + random.below(4) as u32)
            })
            .collect();
        selections.sort_unstable();
        selections.push((last, 4));
        let selections = selections
            .into_iter()
            .map(|(index, id)| TaskAction::Select(TaskSelection::new(id, utc(index))));
        let task = Task {
            points,
            rules: TaskRules {
                rule_set: RuleSet::Aat,
                ..Default::default()
            },
            actions: std::iter::once(start).chain(selections).collect(),
            ..Default::default()
        };
        let course = Course::of_task(&task);
        let reached = Progress::derive(&course, &task, &fixes).reached().to_vec();
        Self {
            task,
            course,
            fixes,
            reached,
        }
    }

    /// Removes the tracks between all fixes, because the complete search knows no places between two fixes. The
    /// [reached points](Self::reached) stay those of the original tracks.
    fn without_tracks(&self) -> Vec<AcceptedFix<PositionReport>> {
        let mut fixes = self.fixes.clone();
        fixes[1..].iter_mut().for_each(|it| it.follows_jump = true);
        fixes
    }

    /// Returns the scored distance from a complete search.
    fn scored_distance(&self) -> Option<f64> {
        let end = self.course.centers[4]?;
        // The finish cylinder has a radius of 5 km.
        let to_finish = |place: LatLon| place.distance(end).as_meters() - 5_000.;
        let [start, areas @ .., Some(finish)] = &self.reached[..] else {
            return None;
        };
        let reached = (1..).zip(areas).filter(|(_, time)| time.is_some());
        let reached: Vec<_> = reached.map(|(area, _)| area).collect();
        self.complete_search((*start)?, &reached, 4, finish.utc(), to_finish)
    }

    /// Returns the covered distance at the fix `last` from a complete search for each reached area and for the start.
    fn covered_distance(
        &self,
        reached: &[Option<TaskTime>],
        next: usize,
        last: PositionReport,
    ) -> Option<f64> {
        let is_later = |index: usize| reached[index..4].iter().any(Option::is_some);
        let is_skipped =
            |index: usize| reached[index].is_none() && (index < next || is_later(index));
        let ends: Vec<_> = (1..5).filter(|index| !is_skipped(*index)).collect();
        let covered = (0..ends.len()).map(|count| {
            let (before, end) = (&ends[..count], ends[count]);
            let is_reached = |area: &usize| reached[*area].is_some_and(|it| it.utc() <= last.utc);
            if !before.last().is_none_or(is_reached) {
                return None;
            }
            let nearest = match &self.course.zones[end] {
                Some(PlacedZone::Sector(zone)) if end < 4 => zone.nearest_place(last.position),
                _ => self.course.centers[end]?,
            };
            let rest = last.position.distance(nearest).as_meters();
            let part = |place: LatLon| (place.distance(nearest).as_meters() - rest).max(0.);
            self.complete_search(reached[0]?, before, end, last.utc, part)
        });
        covered.flatten().max_by(f64::total_cmp)
    }

    /// Returns the length of the best way through the areas before the point at `end` from a comparison of all pairs of
    /// fixes until `last`. The way goes through the `reached` areas, and the others are skipped. `to_end` returns the
    /// length of its last part. `None` when no fixes give a way through all reached areas.
    fn complete_search(
        &self,
        start: TaskTime,
        reached: &[usize],
        end: usize,
        last: UtcInstant,
        to_end: impl Fn(LatLon) -> f64,
    ) -> Option<f64> {
        // The first place is that of the start.
        let mut places = vec![position_at(&self.fixes, start.utc())?];
        let fixes = self.fixes.iter().map(|it| it.fix);
        let fixes = fixes.filter(|fix| (start.utc()..=last).contains(&fix.utc));
        places.extend(fixes.map(|fix| fix.position));
        let distance_to = |index: usize, place: LatLon| {
            let zone = self.course.zones[index].as_ref();
            zone.map_or(f64::INFINITY, |zone| zone.distance(place).as_meters())
        };

        let deviations = reached.iter().map(|&area| {
            let deviation = |place: &LatLon| match distance_to(area, *place) {
                0. => 0.,
                _ => f64::INFINITY,
            };
            // The place of the start is not a fix.
            let fixes = places[1..].iter().map(deviation);
            std::iter::once(f64::INFINITY).chain(fixes).collect()
        });
        let origin = self.course.centers[0]?;
        let scored = longest_way(origin, &places, &deviations.collect::<Vec<_>>(), &to_end)?;

        let mut way = 0.;
        let (mut from, mut first) = (origin, 0);
        let mut areas = 1..end;
        let next = reached.iter().copied().zip(scored).map(Some).chain([None]);
        for next in next {
            let skipped = areas
                .by_ref()
                .take_while(|area| next.is_none_or(|(next, _)| next != *area));
            let last = next.map_or(places.len() - 1, |(_, place)| place);
            let to_next = |place: LatLon| match next {
                Some((_, next)) => place.distance(places[next]).as_meters(),
                None => to_end(place),
            };
            let window = &places[first..=last];
            let deviations = skipped.map(|area| {
                let mut deviations: Vec<_> =
                    window.iter().map(|it| distance_to(area, *it)).collect();
                // The place of the start is between two fixes, and each other place is a fix.
                deviations[0] = deviations[0].max(if first == 0 { INTERPOLATED } else { 0. });
                deviations
            });
            for place in longest_way(from, window, &deviations.collect::<Vec<_>>(), to_next)? {
                way += from.distance(window[place]).as_meters();
                from = window[place];
            }
            way += to_next(from);
            (from, first) = (places[last], last);
        }
        Some(way)
    }
}

/// Returns the index of one place for each area, in the order of the places. `deviations` has the deviations of all
/// places from each area. The sum of these is as small as possible, and the way is then as long as possible.
fn longest_way(
    origin: LatLon,
    places: &[LatLon],
    deviations: &[Vec<f64>],
    to_end: impl Fn(LatLon) -> f64,
) -> Option<Vec<usize>> {
    let compare = |a: &(f64, f64, Vec<usize>), b: &(f64, f64, Vec<usize>)| {
        a.0.total_cmp(&b.0).then(b.1.total_cmp(&a.1))
    };
    // The deviation, the length, and the places of the best way to each place.
    let mut ways: Vec<Vec<_>> = vec![vec![(0., 0., Vec::new())]; places.len()];
    for deviations in deviations {
        let way_to = |to: usize| {
            let earlier = ways[..=to]
                .iter()
                .flatten()
                .map(|(deviation, way, indexes)| {
                    let from = indexes.last().map_or(origin, |index| places[*index]);
                    let way = way + from.distance(places[to]).as_meters();
                    (
                        deviation + deviations[to],
                        way,
                        [&indexes[..], &[to]].concat(),
                    )
                });
            earlier
                .filter(|way| way.0.is_finite())
                .min_by(compare)
                .into_iter()
                .collect()
        };
        ways = (0..places.len()).map(way_to).collect();
    }
    let ways = ways.into_iter().flatten().map(|(deviation, way, indexes)| {
        let last = indexes.last().map_or(origin, |index| places[*index]);
        (deviation, way + to_end(last), indexes)
    });
    Some(ways.min_by(compare)?.2)
}

fn point(id: u32, place: LatLon) -> TaskPoint {
    TaskPoint::new(
        id,
        NavigationTarget::MapPosition {
            latitude_degrees: place.latitude().as_degrees(),
            longitude_degrees: place.longitude().as_degrees(),
        },
    )
}

fn utc(index: i64) -> UtcInstant {
    UtcInstant::from_unix_milliseconds(index * 100_000)
}

#[test]
fn the_scored_distance_is_that_of_a_complete_search() {
    let mut random = Random(1);
    // The number of compared flights by the number of reached areas
    let mut compared = [0; 4];
    for _ in 0..400 {
        let flight = Flight::random(&mut random);
        let Some(expected) = flight.scored_distance() else {
            continue;
        };
        let fixes = flight.without_tracks();
        let route = assert_some!(scored_route(&flight.course, &flight.reached, &fixes));
        let distance = route.distance.as_meters();
        assert_abs_diff_eq!(distance, expected, epsilon = 1e-3);
        compared[flight.reached[1..4].iter().flatten().count()] += 1;
    }
    assert_ge!(compared.iter().min(), Some(&5));
}

#[test]
fn the_covered_distance_and_the_places_are_those_of_a_complete_search() {
    let mut random = Random(2);
    // The number of compared fixes by the number of reached areas, and by the number of skipped ones before the next point
    let (mut compared, mut compared_skipped) = ([0; 4], [0; 4]);
    for _ in 0..60 {
        let flight = Flight::random(&mut random);
        let fixes = flight.without_tracks();
        let mut covered = None;
        for count in 3..flight.fixes.len() {
            let last = flight.fixes[count - 1].fix;
            let mut task = flight.task.clone();
            task.actions.retain(|action| action.utc() <= last.utc);
            let progress = Progress::derive(&flight.course, &task, &flight.fixes[..count]);
            let (reached, Some(next)) = (progress.reached(), progress.next()) else {
                continue;
            };
            covered =
                CoveredDistance::update(covered, &flight.course, reached, next, &fixes[..count]);
            if random.below(4) > 0 {
                continue;
            }
            let covered = assert_some!(&mut covered);
            let areas: Vec<_> = (1..next).filter(|area| reached[*area].is_some()).collect();
            let start = assert_some!(reached[0]);
            let target = random.place(assert_some!(flight.course.centers[next]), 45.);
            let to_target = |place: LatLon| place.distance(target).as_meters();
            let expected = flight.complete_search(start, &areas, next, last.utc, to_target);
            let places = covered.places_before(&flight.course, &fixes[..count], next, target);
            // Without the tracks, a reached area can have no place.
            assert_eq!(places.is_some(), expected.is_some());
            if let Some((places, expected)) = places.zip(expected) {
                assert_eq!(places.len(), next);
                let legs = places.windows(2).map(|leg| leg[0].distance(leg[1]));
                let way = legs.map(Length::as_meters).sum::<f64>() + to_target(places[next - 1]);
                assert_abs_diff_eq!(way, expected, epsilon = 1e-3);
            }

            let expected = |fix| assert_some!(flight.covered_distance(reached, next, fix));
            let distance = expected(last);
            assert_abs_diff_eq!(covered.last().as_meters(), distance, epsilon = 1e-3);
            // The last hour has 36 fixes before the last one.
            let first = fixes.partition_point(|it| it.fix.utc < start.utc());
            let first = first.max(count.saturating_sub(37));
            let earlier = first + random.below((count - first) as u64) as usize;
            let earlier = flight.fixes[earlier].fix;
            let growth = distance - expected(earlier);
            let since = covered.since(earlier.utc).as_meters();
            assert_abs_diff_eq!(since, growth, epsilon = 1e-3);
            compared[reached[1..4].iter().flatten().count()] += 1;
            let skipped = reached[1..next].iter().filter(|time| time.is_none());
            compared_skipped[skipped.count()] += 1;
        }
    }
    assert_ge!(compared.iter().chain(&compared_skipped).min(), Some(&5));
}
