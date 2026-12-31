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

    /// Returns the longest distance through one fix in each reached area, or `None` when no fixes give a way
    /// through all of them. This compares all pairs of fixes.
    fn complete_search(&self) -> Option<f64> {
        let [Some(start), areas @ .., Some(finish)] = &self.reached[..] else {
            return None;
        };
        let scored = self.fixes.iter().map(|it| it.fix);
        let scored = scored.filter(|fix| (start.utc()..=finish.utc()).contains(&fix.utc));
        let origin = self.course.centers[0]?;
        let places: Vec<_> = std::iter::once(origin)
            .chain(scored.map(|fix| fix.position))
            .collect();
        let distance = |from: LatLon, to: LatLon| from.distance(to).as_meters();

        // The longest way to each place as the one in the last area. At first, there is only the origin.
        let mut ways = vec![None; places.len()];
        ways[0] = Some(0.);
        for (index, _) in (1..).zip(areas).filter(|(_, time)| time.is_some()) {
            let zone = self.course.zones[index].as_ref()?;
            let way_to = |to: usize| {
                let earlier = (0..=to).filter(|_| to > 0 && zone.contains(places[to]));
                let ways = earlier
                    .filter_map(|from| Some(ways[from]? + distance(places[from], places[to])));
                ways.max_by(f64::total_cmp)
            };
            ways = (0..places.len()).map(way_to).collect();
        }
        let end = self.course.centers[4]?;
        let ways = places.iter().zip(ways);
        // The finish cylinder has a radius of 5 km.
        let ways = ways.filter_map(|(place, way)| Some(way? + distance(*place, end) - 5_000.));
        ways.max_by(f64::total_cmp)
    }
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
    let mut compared = 0;
    for _ in 0..200 {
        let flight = Flight::random(&mut random);
        // Without a fix in each reached area, a place between two fixes counts.
        let Some(expected) = flight.complete_search() else {
            continue;
        };
        let distance = scored_distance(&flight.course, &flight.reached, &flight.fixes);
        let distance = assert_some!(distance).as_meters();
        assert_abs_diff_eq!(distance, expected, epsilon = 1e-3);
        compared += 1;
    }
    assert_ge!(compared, 100);
}
