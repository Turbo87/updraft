//! The projection of the OPERA composite.
//!
//! This is the Lambert azimuthal equal-area projection of the WGS 84 ellipsoid, with the center at
//! 55°N 10°E. The formulas are from method 9820 of the EPSG guidance note 7-2.

use std::sync::LazyLock;
use updraft_geo::LatLon;

const SEMI_MAJOR_AXIS_METERS: f64 = 6_378_137.;
const FLATTENING: f64 = 1. / 298.257_223_563;
/// The square of the eccentricity.
const E2: f64 = FLATTENING * (2. - FLATTENING);
const CENTER_LATITUDE_DEGREES: f64 = 55.;
const CENTER_LONGITUDE_DEGREES: f64 = 10.;
/// The column and the row of the projection center.
const CENTER: [f64; 2] = [1950., 2100.];
const CELL_METERS: f64 = 1000.;

/// A position in the composite in cells, from its north-west corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridPoint {
    pub column: f64,
    pub row: f64,
}

struct Constants {
    e: f64,
    /// `q` at the pole.
    q_pole: f64,
    /// The sine and the cosine of the authalic latitude of the center.
    sin_center: f64,
    cos_center: f64,
    /// The radius of the sphere with the same surface, in cells.
    radius: f64,
    /// Corrects the scale along the meridian of the center.
    d: f64,
}

static CONSTANTS: LazyLock<Constants> = LazyLock::new(|| {
    let e = E2.sqrt();
    let q_pole = q(1., e);
    let (sin_latitude, cos_latitude) = CENTER_LATITUDE_DEGREES.to_radians().sin_cos();
    let sin_center = q(sin_latitude, e) / q_pole;
    let cos_center = (1. - sin_center * sin_center).sqrt();
    let semi_major_axis = SEMI_MAJOR_AXIS_METERS / CELL_METERS;
    let radius = semi_major_axis * (q_pole / 2.).sqrt();
    let m = cos_latitude / (1. - E2 * sin_latitude * sin_latitude).sqrt();
    Constants {
        e,
        q_pole,
        sin_center,
        cos_center,
        radius,
        d: semi_major_axis * m / (radius * cos_center),
    }
});

/// Returns the EPSG value `q`, which is proportional to the surface between the equator and a
/// latitude.
fn q(sin_latitude: f64, e: f64) -> f64 {
    let e_sin = e * sin_latitude;
    (1. - E2) * (sin_latitude / (1. - e_sin * e_sin) + e_sin.atanh() / e)
}

impl GridPoint {
    /// Projects a position. The result can be outside the composite.
    ///
    /// The values are not finite at the point opposite the center.
    pub fn from_position(position: LatLon) -> Self {
        let c = &*CONSTANTS;
        let sin = q(position.latitude().as_radians().sin(), c.e) / c.q_pole;
        let cos = (1. - sin * sin).max(0.).sqrt();
        let longitude = position.longitude().as_degrees() - CENTER_LONGITUDE_DEGREES;
        let (sin_longitude, cos_longitude) = longitude.to_radians().sin_cos();
        let cos_distance = c.sin_center * sin + c.cos_center * cos * cos_longitude;
        let scale = c.radius * (2. / (1. + cos_distance)).sqrt();
        let east = scale * c.d * cos * sin_longitude;
        let north = scale / c.d * (c.cos_center * sin - c.sin_center * cos * cos_longitude);
        Self {
            column: CENTER[0] + east,
            row: CENTER[1] - north,
        }
    }

    /// Returns the position of a point in the composite.
    pub fn position(self) -> LatLon {
        let c = &*CONSTANTS;
        let east = (self.column - CENTER[0]) / c.d;
        let north = (CENTER[1] - self.row) * c.d;
        let rho = east.hypot(north);
        if rho == 0. {
            return LatLon::from_degrees(CENTER_LATITUDE_DEGREES, CENTER_LONGITUDE_DEGREES);
        }
        let (sin_distance, cos_distance) = (2. * (rho / (2. * c.radius)).asin()).sin_cos();
        let sin = cos_distance * c.sin_center + north * sin_distance * c.cos_center / rho;
        let authalic = sin.asin();
        let e4 = E2 * E2;
        let e6 = e4 * E2;
        let latitude = authalic
            + (E2 / 3. + 31. * e4 / 180. + 517. * e6 / 5040.) * (2. * authalic).sin()
            + (23. * e4 / 360. + 251. * e6 / 3780.) * (4. * authalic).sin()
            + (761. * e6 / 45360.) * (6. * authalic).sin();
        let longitude = (east * sin_distance)
            .atan2(rho * c.cos_center * cos_distance - north * c.sin_center * sin_distance);
        LatLon::from_degrees(
            latitude.to_degrees(),
            CENTER_LONGITUDE_DEGREES + longitude.to_degrees(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;

    /// The expected values are from `gdaltransform`.
    #[test]
    fn matches_gdal_in_both_directions() {
        for (latitude, longitude, column, row) in [
            (55., 10., 1950., 2100.),
            (50.5, 9.5, 1914.501175496, 2600.533523177),
            (67., -39.5, -0.730055423, 2.925561512),
            (67., 57., 3822.582096556, 75.088714200),
            (32., -10., 46.534842293, 4384.194247841),
            (32., 29., 3760.542063642, 4408.958502299),
        ] {
            let position = LatLon::from_degrees(latitude, longitude);
            let point = GridPoint::from_position(position);
            assert_abs_diff_eq!(point.column, column, epsilon = 1e-6);
            assert_abs_diff_eq!(point.row, row, epsilon = 1e-6);

            let position = point.position();
            assert_abs_diff_eq!(position.latitude().as_degrees(), latitude, epsilon = 1e-7);
            assert_abs_diff_eq!(position.longitude().as_degrees(), longitude, epsilon = 1e-7);
        }
    }
}
