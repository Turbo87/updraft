use serde::{Deserialize, Serialize};
use updraft_polar::{GlidePolar, PolarCoefficients};
use updraft_units::{Mass, Speed};

/// The glide polar of an aircraft configuration.
///
/// The three points describe a usable curve. See [`PolarPreview::evaluation`] for
/// the conditions. Deserialization fails for other points.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(try_from = "PolarValues", into = "PolarValues")]
pub struct AircraftPolar {
    values: PolarValues,
    glide_polar: GlidePolar,
}

impl AircraftPolar {
    /// Returns the polar at its reference mass and with a clean wing.
    pub fn glide_polar(&self) -> GlidePolar {
        self.glide_polar
    }

    /// Returns the polar with its performance values for clients.
    pub fn published(&self) -> PublishedPolar {
        PublishedPolar {
            values: self.values,
            evaluation: PolarEvaluation::new(&self.glide_polar),
        }
    }
}

impl TryFrom<PolarValues> for AircraftPolar {
    type Error = InvalidPolar;

    fn try_from(values: PolarValues) -> Result<Self, InvalidPolar> {
        let points = values.speeds_and_sink_rates();
        let coefficients = PolarCoefficients::from_points(points).ok_or(InvalidPolar)?;
        let fastest = points.map(|(speed, _)| speed.as_meters_per_second());
        let fastest = fastest.into_iter().fold(0., f64::max);
        if coefficients.min_sink_speed().as_meters_per_second() >= fastest {
            return Err(InvalidPolar);
        }
        let reference_mass = Mass::from_kilograms(values.reference_mass_kilograms);
        let glide_polar = GlidePolar::new(coefficients, reference_mass).ok_or(InvalidPolar)?;
        Ok(Self {
            values,
            glide_polar,
        })
    }
}

impl TryFrom<updraft_aircraft_presets::Polar> for AircraftPolar {
    type Error = InvalidPolar;

    fn try_from(polar: updraft_aircraft_presets::Polar) -> Result<Self, InvalidPolar> {
        Self::try_from(PolarValues {
            points: polar.points.map(|(speed, sink)| PolarPoint {
                speed_meters_per_second: speed.as_meters_per_second(),
                sink_meters_per_second: sink.as_meters_per_second(),
            }),
            reference_mass_kilograms: polar.reference_mass.as_kilograms(),
        })
    }
}

impl From<AircraftPolar> for PolarValues {
    fn from(polar: AircraftPolar) -> Self {
        polar.values
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The three points and the reference mass must describe a usable polar")]
pub struct InvalidPolar;

/// Three points of a polar and the total mass at which they are valid.
///
/// The points can have any order.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PolarValues {
    pub points: [PolarPoint; 3],
    pub reference_mass_kilograms: f64,
}

impl PolarValues {
    /// Returns the curve and the performance values for a polar that the pilot
    /// still changes.
    pub fn preview(self) -> PolarPreview {
        let polar = AircraftPolar::try_from(self).ok();
        PolarPreview {
            coefficients: PolarCoefficients::interpolate(self.speeds_and_sink_rates()),
            evaluation: polar.map(|polar| PolarEvaluation::new(&polar.glide_polar)),
        }
    }

    fn speeds_and_sink_rates(&self) -> [(Speed, Speed); 3] {
        self.points.map(|point| {
            (
                Speed::from_meters_per_second(point.speed_meters_per_second),
                Speed::from_meters_per_second(point.sink_meters_per_second),
            )
        })
    }
}

/// The result of [`PolarValues::preview()`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PolarPreview {
    /// The coefficients `[a, b, c]` of the curve through the points, as in
    /// [`PolarEvaluation::coefficients`]. The curve can be unusable for a
    /// glider. It is `null` if two points have the same speed.
    pub coefficients: Option<[f64; 3]>,
    /// The performance values, or `null` if the glide calculation cannot use the
    /// polar:
    ///
    /// - A value is not finite, two points have the same speed, or the reference
    ///   mass is not positive.
    /// - The sink does not have a positive minimum at a positive speed.
    /// - The sink decreases up to the fastest point. Two exchanged sink rates
    ///   are the usual reason.
    pub evaluation: Option<PolarEvaluation>,
}

/// One point of a polar.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PolarPoint {
    pub speed_meters_per_second: f64,
    /// The positive sink rate.
    pub sink_meters_per_second: f64,
}

/// The curve and the performance values of a polar at its reference mass, with a
/// clean wing and in still air.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PolarEvaluation {
    /// The coefficients `[a, b, c]` of the positive sink rate `a·v² + b·v + c` in
    /// m/s, where `v` is the airspeed in m/s.
    pub coefficients: [f64; 3],
    pub best_glide_ratio: f64,
    pub best_glide_speed_meters_per_second: f64,
    /// The positive sink rate at the speed of minimum sink.
    pub min_sink_meters_per_second: f64,
    pub min_sink_speed_meters_per_second: f64,
}

impl PolarEvaluation {
    fn new(polar: &GlidePolar) -> Self {
        let coefficients = polar.coefficients();
        Self {
            coefficients: [coefficients.a(), coefficients.b(), coefficients.c()],
            best_glide_ratio: polar.best_glide_ratio(),
            best_glide_speed_meters_per_second: polar.best_glide_speed().as_meters_per_second(),
            min_sink_meters_per_second: polar.min_sink_rate().as_meters_per_second(),
            min_sink_speed_meters_per_second: polar.min_sink_speed().as_meters_per_second(),
        }
    }
}

/// The projection of an [`AircraftPolar`] for clients.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PublishedPolar {
    pub values: PolarValues,
    pub evaluation: PolarEvaluation,
}

/// The finite, positive wing area of an aircraft configuration in square meters.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct WingArea(f64);

impl WingArea {
    pub fn square_meters(self) -> f64 {
        self.0
    }
}

impl<'de> Deserialize<'de> for WingArea {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        f64::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl TryFrom<f64> for WingArea {
    type Error = InvalidWingArea;

    fn try_from(square_meters: f64) -> Result<Self, InvalidWingArea> {
        if square_meters.is_finite() && square_meters > 0. {
            Ok(Self(square_meters))
        } else {
            Err(InvalidWingArea)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The wing area must be finite and positive")]
pub struct InvalidWingArea;

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;
    use claims::{assert_err, assert_none, assert_ok, assert_some};

    /// Returns a polar from speeds in km/h and sink rates in m/s.
    fn polar(points: [(f64, f64); 3], reference_mass_kilograms: f64) -> PolarValues {
        PolarValues {
            points: points.map(|(kilometers_per_hour, sink_meters_per_second)| PolarPoint {
                speed_meters_per_second: kilometers_per_hour / 3.6,
                sink_meters_per_second,
            }),
            reference_mass_kilograms,
        }
    }

    const POINTS: [(f64, f64); 3] = [(90., 0.6), (130., 0.97), (170., 1.92)];

    #[test]
    fn evaluation_has_the_performance_values() {
        let evaluation = assert_some!(polar(POINTS, 346.5).preview().evaluation);
        assert_relative_eq!(evaluation.best_glide_ratio, 43.58, epsilon = 0.01);
        let kilometers_per_hour = evaluation.best_glide_speed_meters_per_second * 3.6;
        assert_relative_eq!(kilometers_per_hour, 102.1, epsilon = 0.1);
        assert_relative_eq!(
            evaluation.min_sink_meters_per_second,
            0.594,
            epsilon = 0.001
        );
        let kilometers_per_hour = evaluation.min_sink_speed_meters_per_second * 3.6;
        assert_relative_eq!(kilometers_per_hour, 84.5, epsilon = 0.1);

        let [a, b, c] = evaluation.coefficients;
        for (kilometers_per_hour, sink) in POINTS {
            let speed = kilometers_per_hour / 3.6;
            assert_relative_eq!((a * speed + b) * speed + c, sink, epsilon = 1e-12);
        }
    }

    #[test]
    fn points_can_have_any_order() {
        let [first, second, third] = POINTS;
        let sorted = assert_some!(polar(POINTS, 346.5).preview().evaluation);
        let mixed = assert_some!(polar([third, first, second], 346.5).preview().evaluation);
        assert_relative_eq!(
            mixed.best_glide_ratio,
            sorted.best_glide_ratio,
            epsilon = 1e-9
        );
    }

    #[test]
    fn unusable_polars_have_no_evaluation() {
        let [first, second, third] = POINTS;
        for (reason, points, mass) in [
            ("equal speeds", [first, (90., 0.97), third], 346.5),
            ("wrong curvature", [first, (130., 1.9), third], 346.5),
            (
                "negative sink",
                [(90., -0.6), (130., -0.97), (170., -1.92)],
                346.5,
            ),
            ("no sink", [(90., 0.), (130., 0.2), (170., 1.)], 346.5),
            (
                "sink only decreases",
                [(90., 1.92), (130., 0.97), (170., 0.6)],
                346.5,
            ),
            ("missing speed", [(0., 0.), second, third], 346.5),
            ("not finite", [(f64::NAN, 0.6), second, third], 346.5),
            ("no mass", POINTS, 0.),
            ("negative mass", POINTS, -346.5),
        ] {
            assert_none!(polar(points, mass).preview().evaluation, "{reason}");
        }
    }

    #[test]
    fn unusable_polars_can_have_a_curve() {
        let preview = polar([(90., 1.92), (130., 0.97), (170., 0.6)], 346.5).preview();
        assert_some!(preview.coefficients);
        let preview = polar([(90., 0.6), (90., 0.97), (170., 1.92)], 346.5).preview();
        assert_none!(preview.coefficients);
    }

    #[test]
    fn unusable_values_do_not_deserialize() {
        let valid = assert_ok!(serde_json::to_value(polar(POINTS, 346.5)));
        let restored: AircraftPolar = assert_ok!(serde_json::from_value(valid.clone()));
        assert_eq!(assert_ok!(serde_json::to_value(restored)), valid);

        let invalid = assert_ok!(serde_json::to_value(polar(POINTS, 0.)));
        assert_err!(serde_json::from_value::<AircraftPolar>(invalid));
        for wing_area in ["0.0", "-10.5"] {
            assert_err!(serde_json::from_str::<WingArea>(wing_area));
        }
    }
}
