use crate::climb::Velocity;
use updraft_polar::GlidePolar;
use updraft_units::{Length, Speed};

/// Predicts the time for a way with the MacCready theory: the glider glides at the best speed for the MacCready setting,
/// and it climbs with this setting as the climb rate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prediction {
    /// `None` with a MacCready setting of 0, because the theory then has no climbs.
    speeds: Option<Speeds>,
    /// The height in meters that the glider can use before it must climb. When it is negative, the glider must gain this
    /// height until the end of the way.
    height: f64,
    wind: Velocity,
}

/// The speeds in calm air in m/s.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Speeds {
    glide: f64,
    /// The sink rate at the glide speed.
    sink: f64,
    climb: f64,
    /// The average speed of glides and climbs without a loss of height.
    average: f64,
}

impl Prediction {
    /// `altitude` gives the air density. `height` is the present altitude above the arrival height at the end of the way.
    pub fn new(
        polar: &GlidePolar,
        mac_cready: Speed,
        altitude: Length,
        height: Length,
        wind: Velocity,
    ) -> Self {
        let distance = Length::from_kilometers(1.);
        let climb = mac_cready.as_meters_per_second();
        let calm = Speed::ZERO;
        let solution = polar.solve_glide(distance, altitude, mac_cready, calm, calm);
        let solution = solution.filter(|_| climb > 0.);
        let speeds = solution.map(|solution| {
            let glide = solution.true_air_speed.as_meters_per_second();
            let sink = glide * solution.height_loss.as_meters() / distance.as_meters();
            Speeds {
                glide,
                sink,
                climb,
                average: glide * climb / (climb + sink),
            }
        });
        Self {
            speeds,
            height: height.as_meters(),
            wind,
        }
    }

    /// Returns the time in seconds for these legs. Each leg has its parts to the east and to the north in meters. The time
    /// is infinite with a MacCready setting of 0, and when the wind prevents the flight on a leg.
    ///
    /// The glider first uses its height. The wind acts on glides and climbs, so it is added to the average speed.
    pub fn time(&self, legs: impl IntoIterator<Item = [f64; 2]>) -> f64 {
        let Some(speeds) = &self.speeds else {
            return f64::INFINITY;
        };
        let mut height = self.height.max(0.);
        // The time to climb back to the arrival height, in which the wind also moves the glider.
        let mut climb_time = (-self.height).max(0.) / speeds.climb;
        let mut time = climb_time;
        for [east, north] in legs {
            let distance = east.hypot(north);
            if distance == 0. {
                continue;
            }
            let wind = [self.wind.east, self.wind.north];
            let [wind_east, wind_north] = wind.map(Speed::as_meters_per_second);
            let tailwind = (wind_east * east + wind_north * north) / distance;
            let crosswind = (wind_east * north - wind_north * east) / distance;
            // Not a number or below 0 when the wind is too strong
            let ground_speed =
                |air_speed: f64| (air_speed * air_speed - crosswind * crosswind).sqrt() + tailwind;
            let [glide_speed, average_speed] = [speeds.glide, speeds.average].map(ground_speed);
            if glide_speed.is_nan() || glide_speed <= 0. {
                return f64::INFINITY;
            }
            let loss = speeds.sink / glide_speed;
            let glide = distance.min(height / loss);
            height -= glide * loss;
            let rest = (distance - glide - tailwind * climb_time).max(0.);
            climb_time = 0.;
            time += glide / glide_speed;
            if rest > 0. {
                if average_speed.is_nan() || average_speed <= 0. {
                    return f64::INFINITY;
                }
                time += rest / average_speed;
            }
        }
        time
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensor_fusion::polar_support::polar;
    use approx::assert_relative_eq;
    use claims::{assert_lt, assert_some};

    const NORTH_100_KM: [f64; 2] = [0., 100_000.];

    fn prediction(mac_cready: f64, height: f64, [east, north]: [f64; 2]) -> Prediction {
        let speed = Speed::from_meters_per_second;
        let height = Length::from_meters(height);
        let wind = Velocity {
            east: speed(east),
            north: speed(north),
        };
        Prediction::new(&polar(), speed(mac_cready), Length::ZERO, height, wind)
    }

    /// Flies to the north in many short glides, with a climb after each one, until the way ends at this height.
    fn simulate(mac_cready: f64, height: f64, [east, north]: [f64; 2]) -> f64 {
        let speeds = assert_some!(prediction(mac_cready, 0., [0., 0.]).speeds);
        let forward = (speeds.glide.powi(2) - east.powi(2)).sqrt() + north;
        let (mut way, mut time, mut height) = (0., 0., height);
        while way < 100_000. {
            if height <= 0. {
                time += 1. / speeds.climb;
                way += north / speeds.climb;
                height += 1.;
            } else {
                time += 0.1;
                way += forward * 0.1;
                height -= speeds.sink * 0.1;
            }
        }
        time
    }

    #[test]
    fn a_way_without_height_takes_the_average_speed() {
        for mac_cready in [0.5, 1., 2., 4.] {
            let speed = polar().cross_country_speed(Speed::from_meters_per_second(mac_cready));
            let time = prediction(mac_cready, 0., [0., 0.]).time([NORTH_100_KM]);
            let expected = 100_000. / speed.as_meters_per_second();
            assert_relative_eq!(time, expected, max_relative = 1e-3);
        }
    }

    #[test]
    fn the_time_is_that_of_a_simulated_flight() {
        for (mac_cready, height, north) in [
            (1., 0., 0.),
            (1., 1000., 0.),
            (2., 5000., 0.),
            (2., -500., 0.),
            (1., 1000., -8.),
            (1., -500., -8.),
            (1., 1000., 8.),
            (1., -500., 8.),
        ] {
            let wind = [0., north];
            let time = prediction(mac_cready, height, wind).time([NORTH_100_KM]);
            let expected = simulate(mac_cready, height, wind);
            assert_relative_eq!(time, expected, max_relative = 2e-3);
        }
    }

    #[test]
    fn each_leg_has_its_own_wind() {
        let time = |wind| prediction(1., 0., wind).time([NORTH_100_KM, [0., -100_000.]]);
        let out = prediction(1., 0., [0., 8.]).time([NORTH_100_KM]);
        let back = prediction(1., 0., [0., -8.]).time([NORTH_100_KM]);
        assert_relative_eq!(time([0., 8.]), out + back, max_relative = 1e-9);
        assert!(time([0., 8.]) > time([0., 0.]));
        assert_relative_eq!(time([8., 0.]), time([-8., 0.]), max_relative = 1e-9);
        assert!(time([8., 0.]) > time([0., 0.]));
    }

    #[test]
    fn the_time_is_infinite_without_a_climb_rate_and_in_a_wind_that_is_too_strong() {
        assert_eq!(
            prediction(0., 1000., [0., 0.]).time([NORTH_100_KM]),
            f64::INFINITY
        );
        for wind in [[0., -30.], [30., 0.]] {
            assert_eq!(
                prediction(0.5, 0., wind).time([NORTH_100_KM]),
                f64::INFINITY
            );
        }
        // A direct glide against this wind needs no climb.
        let time = prediction(0.5, 2500., [0., -20.]).time([[0., 10_000.]]);
        assert_lt!(time, 600.);
    }
}
