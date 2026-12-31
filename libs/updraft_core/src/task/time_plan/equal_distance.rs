/// A place in meters on a flat map: the distance to the side and the distance ahead.
type Place = [f64; 2];

/// All places in an area that give the same task distance as its target.
///
/// They are on an ellipse. Its foci are the places before and after the area. The map has the place before the area at the
/// center, and the target straight ahead.
#[derive(Debug)]
pub struct EqualDistance {
    /// The distance from the center to the target.
    target_ahead: f64,
    following: Place,
    /// The length of the way from the center over the target to the following place.
    task_distance: f64,
}

impl EqualDistance {
    pub fn new(target_ahead: f64, following: Place) -> Self {
        let task_distance = target_ahead + distance([0., target_ahead], following);
        Self {
            target_ahead,
            following,
            task_distance,
        }
    }

    /// Returns the far one of the two places on the ellipse that are this distance to the side of the center. The result is
    /// not a number when the ellipse is not wide enough.
    pub fn at(&self, side: f64) -> Place {
        // With the length `total` of the way, the distance to the following place is `total` minus the distance to the
        // center. The square of this equation has no root any more: `2 * total * to_following = sum - 2 * ahead * y`.
        let ([x, y], total) = (self.following, self.task_distance);
        let sum = total * total + x * x + y * y - 2. * side * x;
        let a = total * total - y * y;
        let half_b = y * sum / 2. - total * total * y;
        let c = total * total * (y * y + (side - x).powi(2)) - sum * sum / 4.;
        [side, (-half_b + (half_b * half_b - a * c).sqrt()) / a]
    }

    /// Returns the place to which the target can move, so that the way from the glider to the following place becomes
    /// shorter. `is_inside` tells whether a place is in the area.
    ///
    /// The target does not move farther to the side than the glider is, and in total not more than two times this distance.
    /// Without these limits, a circle near the place before the area would move the target across the complete area. In an
    /// area almost on the direct way, a small movement to the side would move it far along the way.
    pub fn in_front_of(&self, glider: Place, is_inside: impl Fn(Place) -> bool) -> Place {
        let target = [0., self.target_ahead];
        let (offset, direction) = (glider[0].abs(), glider[0].signum());
        let place = |side: f64| self.at(side * direction);
        let way = |side| distance(glider, place(side)) + distance(place(side), self.following);

        // Each condition changes at most once on the way to the side: the way becomes shorter up to the best place, and the
        // places are in the area up to its edge.
        const STEP: f64 = 1.;
        let limit = search(offset, super::SEARCH_STEPS, |side| {
            distance(place(side), target) <= 2. * offset && way(side + STEP) < way(side)
        });
        if limit < STEP {
            return target;
        }
        if is_inside(place(limit)) {
            return place(limit);
        }
        place(search(limit, super::EDGE_STEPS, |side| {
            is_inside(place(side))
        }))
    }
}

fn distance(a: Place, b: Place) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Returns the highest value from 0 to `limit` up to which the condition applies. Half of the range remains after a step.
pub fn search(limit: f64, steps: u32, condition: impl Fn(f64) -> bool) -> f64 {
    let (mut low, mut high) = (0., limit);
    for _ in 0..steps {
        let middle = f64::midpoint(low, high);
        if condition(middle) {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use claims::{assert_gt, assert_le, assert_lt};

    const FOLLOWING: [Place; 4] = [
        [50_000., 30_000.],
        [-60_000., 90_000.],
        [-40_000., -10_000.],
        [0., 0.],
    ];

    #[test]
    fn each_place_gives_the_same_task_distance() {
        for following in FOLLOWING {
            let line = EqualDistance::new(60_000., following);
            assert_abs_diff_eq!(line.at(0.)[1], 60_000., epsilon = 1e-6);
            for side in [-8_000., -500., 700., 8_000.] {
                let place = line.at(side);
                let way = distance([0., 0.], place) + distance(place, following);
                assert_eq!(place[0], side);
                assert_abs_diff_eq!(way, line.task_distance, epsilon = 1e-6);
            }
        }
        assert!(EqualDistance::new(60_000., [0., 0.]).at(70_000.)[1].is_nan());
    }

    #[test]
    fn a_target_moves_to_the_side_of_the_glider() {
        for following in FOLLOWING {
            let line = EqualDistance::new(60_000., following);
            let way = |glider, target| distance(glider, target) + distance(target, following);
            for glider in [[-8_000., 40_000.], [5_000., 45_000.]] {
                let target = line.in_front_of(glider, |_| true);
                assert_gt!(target[0] * glider[0], 0.);
                assert_le!(target[0].abs(), glider[0].abs());
                assert_lt!(way(glider, target), way(glider, [0., 60_000.]));

                // The edge of the area is 2 km to the side.
                let target = line.in_front_of(glider, |[side, _]| side.abs() <= 2_000.);
                assert_le!(target[0].abs(), 2_000.);
                assert_gt!(target[0].abs(), 1_500.);
            }
            let target = line.in_front_of([0., 40_000.], |_| true);
            assert_eq!(target, [0., 60_000.]);
        }
    }

    #[test]
    fn a_target_almost_on_the_direct_way_stays_near() {
        let line = EqualDistance::new(60_000., [1_000., 120_000.]);
        let target = line.in_front_of([-900., 40_000.], |_| true);
        assert_le!(distance(target, [0., 60_000.]), 1_800.);
    }
}
