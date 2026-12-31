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
            let area = areas[random.below(3) as usize];
            let count = random.below(12) + 1;
            track.extend((0..count).map(|_| random.place(area, 45.)));
        }
        track.push(places[4]);
        let fixes: Vec<_> = (0..)
            .zip(track)
            .map(|(index, position)| AcceptedFix {
                fix: PositionReport {
                    position,
                    altitude: None,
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
                (index, 1 + random.below(3) as u32)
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
            course,
            fixes,
            reached,
        }
    }

    /// Returns the scored distance from a comparison of all pairs of fixes. `None` when no fixes give a way through all
    /// reached areas.
    fn complete_search(&self) -> Option<f64> {
        let [Some(start), .., Some(finish)] = &self.reached[..] else {
            return None;
        };
        // The first place is that of the start.
        let mut places = vec![position_at(&self.fixes, start.utc())?];
        let fixes = self.fixes.iter().map(|it| it.fix);
        let fixes = fixes.filter(|fix| (start.utc()..=finish.utc()).contains(&fix.utc));
        places.extend(fixes.map(|fix| fix.position));
        let end = self.course.centers[4]?;
        // The finish cylinder has a radius of 5 km.
        let to_finish = |place: LatLon| place.distance(end).as_meters() - 5_000.;
        let distance_to = |index: usize, place: LatLon| {
            let zone = self.course.zones[index].as_ref();
            zone.map_or(f64::INFINITY, |zone| zone.distance(place).as_meters())
        };

        let reached: Vec<_> = (1..4)
            .filter(|index| self.reached[*index].is_some())
            .collect();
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
        let scored = longest_way(origin, &places, &deviations.collect::<Vec<_>>(), to_finish)?;

        let mut way = 0.;
        let (mut from, mut first) = (origin, 0);
        let mut areas = 1..4;
        let next = reached.into_iter().zip(scored).map(Some).chain([None]);
        for next in next {
            let skipped = areas
                .by_ref()
                .take_while(|area| next.is_none_or(|(next, _)| next != *area));
            let last = next.map_or(places.len() - 1, |(_, place)| place);
            let to_next = |place: LatLon| match next {
                Some((_, next)) => place.distance(places[next]).as_meters(),
                None => to_finish(place),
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
        let mut flight = Flight::random(&mut random);
        // The complete search knows no places between two fixes. With a position jump before each fix,
        // `scored_distance()` does not use the track either. The reached points stay those of the original track.
        flight.fixes[2..]
            .iter_mut()
            .for_each(|it| it.follows_jump = true);
        let Some(expected) = flight.complete_search() else {
            continue;
        };
        let distance = scored_distance(&flight.course, &flight.reached, &flight.fixes);
        let distance = assert_some!(distance).as_meters();
        assert_abs_diff_eq!(distance, expected, epsilon = 1e-3);
        compared[flight.reached[1..4].iter().flatten().count()] += 1;
    }
    assert_ge!(compared.iter().min(), Some(&5));
}
