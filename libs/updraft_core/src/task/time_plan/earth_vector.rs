use updraft_geo::LatLon;
use updraft_units::Angle;

const EQUATOR_RADIUS: f64 = 6_378_137.;
const ECCENTRICITY_SQUARED: f64 = 0.006_694_379_990_14;
const MEAN_RADIUS: f64 = 6_371_000.;

/// A place on the WGS84 ellipsoid as a vector from the center of the earth in meters.
///
/// The time plan needs thousands of distances, and an exact geodesic is about 100 times slower.
#[derive(Clone, Copy, Debug)]
pub struct EarthVector([f64; 3]);

impl From<LatLon> for EarthVector {
    fn from(place: LatLon) -> Self {
        let (sin, cos) = place.latitude().sin_cos();
        let (east_sin, east_cos) = place.longitude().sin_cos();
        let normal = EQUATOR_RADIUS / (1. - ECCENTRICITY_SQUARED * sin * sin).sqrt();
        Self([
            normal * cos * east_cos,
            normal * cos * east_sin,
            normal * (1. - ECCENTRICITY_SQUARED) * sin,
        ])
    }
}

impl EarthVector {
    pub fn to_lat_lon(self) -> LatLon {
        let [x, y, z] = self.0;
        let latitude = z.atan2((1. - ECCENTRICITY_SQUARED) * x.hypot(y));
        LatLon::new(
            Angle::from_radians(latitude),
            Angle::from_radians(y.atan2(x)),
        )
    }

    /// Returns the distance to another place in meters. The error is less than 2 m up to 500 km, and less than 20 m up
    /// to 1000 km.
    pub fn distance(self, other: Self) -> f64 {
        let squared = dot(self.minus(other), self.minus(other));
        squared.sqrt() * (1. + squared / (24. * MEAN_RADIUS * MEAN_RADIUS))
    }

    /// Returns the place at a fraction of the way to another place.
    pub fn between(self, other: Self, fraction: f64) -> Self {
        let mut place =
            [0, 1, 2].map(|axis| self.0[axis] + (other.0[axis] - self.0[axis]) * fraction);
        // The straight line goes through the earth, up to 200 m below the ground in the middle of 100 km.
        let radius = |place: [f64; 3]| dot(place, place).sqrt();
        let height = radius(self.0) + (radius(other.0) - radius(self.0)) * fraction;
        let scale = height / radius(place);
        place.iter_mut().for_each(|value| *value *= scale);
        Self(place)
    }

    /// Returns the place that is this distance in meters to the east and to the north. It must be short compared with the
    /// radius of the earth.
    pub fn offset(self, [east, north]: [f64; 2]) -> Self {
        let [to_east, to_north] = self.east_and_north();
        Self([0, 1, 2].map(|axis| self.0[axis] + east * to_east[axis] + north * to_north[axis]))
    }

    /// Returns the distances to the east and to the north from this place to another one in meters, on a flat map that
    /// touches the earth at this place. At 200 km, they are too short by 0.02 %.
    pub fn offset_to(self, other: Self) -> [f64; 2] {
        let way = other.minus(self);
        self.east_and_north().map(|direction| dot(way, direction))
    }

    /// Returns the unit vectors to the east and to the north.
    fn east_and_north(self) -> [[f64; 3]; 2] {
        let [x, y, z] = self.0;
        let from_axis = x.hypot(y);
        let (east_sin, east_cos) = (y / from_axis, x / from_axis);
        let up = [(1. - ECCENTRICITY_SQUARED) * from_axis, z];
        let length = up[0].hypot(up[1]);
        let (cos, sin) = (up[0] / length, up[1] / length);
        [
            [-east_sin, east_cos, 0.],
            [-sin * east_cos, -sin * east_sin, cos],
        ]
    }

    fn minus(self, other: Self) -> [f64; 3] {
        [0, 1, 2].map(|axis| self.0[axis] - other.0[axis])
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use updraft_units::Length;

    #[test]
    fn distances_and_offsets_are_those_on_the_ellipsoid() {
        for place in [(50., 10.), (-33., 149.), (64., -20.), (0.1, 179.9)] {
            let place = LatLon::from_degrees(place.0, place.1);
            let vector = EarthVector::from(place);
            for degrees in [0., 70., 200., 315.] {
                let bearing = Angle::from_degrees(degrees);
                let other = place.destination(bearing, Length::from_kilometers(500.));
                assert_abs_diff_eq!(vector.distance(other.into()), 500_000., epsilon = 2.);

                let near = place.destination(bearing, Length::from_kilometers(20.));
                let (sin, cos) = bearing.sin_cos();
                let offset = [20_000. * sin, 20_000. * cos];
                let [east, north] = vector.offset_to(near.into());
                assert_abs_diff_eq!(east, offset[0], epsilon = 0.1);
                assert_abs_diff_eq!(north, offset[1], epsilon = 0.1);
                let moved = vector.offset(offset).to_lat_lon();
                assert_abs_diff_eq!(moved.distance(near).as_meters(), 0., epsilon = 0.2);

                let middle = vector.between(near.into(), 0.5).to_lat_lon();
                let expected = place.destination(bearing, Length::from_kilometers(10.));
                assert_abs_diff_eq!(middle.distance(expected).as_meters(), 0., epsilon = 0.2);
            }
        }
    }
}
