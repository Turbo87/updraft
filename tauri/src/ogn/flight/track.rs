//! Reads the positions of the flight of today from a WeGlide record, and reduces their number.

use crate::ogn::response::{parse_entries, parse_json};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::collections::HashMap;
use updraft_core::{LatLon, RadioId};
use updraft_geo::CheapRuler;
use updraft_units::Angle;

/// A longer time between two positions is a gap in the track, as in the traffic trails.
const MAX_LINE_SECONDS: i64 = 20;
/// The largest distance between an omitted position and the reduced track, and the largest
/// difference of their altitudes. A circle has a radius of 100 m or more, so it stays round.
const MAX_ERROR_METERS: f64 = 10.;

/// A position on the flight track of a glider.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackPoint {
    unix_milliseconds: i64,
    position: LatLon,
    altitude_msl_meters: f64,
}

/// The values of a [`TrackPoint`] in the order of its fields, with the latitude first. This form needs
/// about a third of the space in JSON.
pub type StoredPoint = (i64, f64, f64, f64);

impl From<TrackPoint> for StoredPoint {
    fn from(point: TrackPoint) -> Self {
        let LatLon {
            latitude_degrees,
            longitude_degrees,
        } = point.position;
        let altitude = point.altitude_msl_meters;
        (
            point.unix_milliseconds,
            latitude_degrees,
            longitude_degrees,
            altitude,
        )
    }
}

impl From<StoredPoint> for TrackPoint {
    fn from(point: StoredPoint) -> Self {
        let (unix_milliseconds, latitude_degrees, longitude_degrees, altitude_msl_meters) = point;
        Self {
            unix_milliseconds,
            position: LatLon {
                latitude_degrees,
                longitude_degrees,
            },
            altitude_msl_meters,
        }
    }
}

/// A position in a record. WeGlide has about one position for each second.
#[derive(Clone, Copy, Deserialize)]
struct RecordedPosition {
    /// The Unix time in seconds.
    time: i64,
    longitude: f64,
    latitude: f64,
    /// The MSL altitude in meters.
    altitude: f64,
}

/// Reads the flight track of a glider from its record.
///
/// The track has a new part after each gap in the reception. A part contains only the positions
/// that are necessary to keep each omitted one within 10 m. An unreadable position is a missing one.
/// The result is empty if WeGlide has no positions of today.
///
/// # Errors
///
/// Returns an error for an invalid record, and if none of its positions is readable.
pub fn parse_flight_track(record: &[u8], radio_id: RadioId) -> Result<Vec<Vec<TrackPoint>>> {
    let name = "WeGlide record";
    let records: HashMap<String, Vec<&RawValue>> = parse_json(name, record)?;
    let mut records = records.into_iter();
    let record = records.find(|(id, _)| id.parse() == Ok(radio_id));
    let entries = record.map(|(_, entries)| entries).unwrap_or_default();
    let mut positions: Vec<RecordedPosition> = parse_entries(name, &entries)?;

    let mut last_time = None;
    positions.retain(|position| {
        let valid = position.is_valid() && last_time.is_none_or(|time| time < position.time);
        if valid {
            last_time = Some(position.time);
        }
        valid
    });
    let parts = positions.chunk_by(|a, b| b.time.saturating_sub(a.time) <= MAX_LINE_SECONDS);
    Ok(parts.map(reduce).collect())
}

impl RecordedPosition {
    fn is_valid(&self) -> bool {
        (-90. ..=90.).contains(&self.latitude) && (-180. ..=180.).contains(&self.longitude)
    }
}

impl From<RecordedPosition> for TrackPoint {
    fn from(recorded: RecordedPosition) -> Self {
        Self {
            unix_milliseconds: recorded.time.saturating_mul(1000),
            position: LatLon {
                latitude_degrees: recorded.latitude,
                longitude_degrees: recorded.longitude,
            },
            altitude_msl_meters: recorded.altitude,
        }
    }
}

/// Keeps the ends of a part, and then again and again the position with the largest error, until
/// all errors are small. This is the Douglas-Peucker algorithm with a comparison at equal times, so
/// it also keeps changes of the speed and of the climb.
fn reduce(part: &[RecordedPosition]) -> Vec<TrackPoint> {
    let last = part.len() - 1;
    let mut kept = vec![false; part.len()];
    kept[0] = true;
    kept[last] = true;
    let mut lines = vec![(0, last)];
    while let Some((start, end)) = lines.pop() {
        let errors = (start + 1..end).map(|i| (i, error_meters(part[start], part[end], part[i])));
        let largest = errors.max_by(|(_, a), (_, b)| a.total_cmp(b));
        if let Some((index, _)) = largest.filter(|(_, error)| *error > MAX_ERROR_METERS) {
            kept[index] = true;
            lines.extend([(start, index), (index, end)]);
        }
    }
    let points = part.iter().zip(kept).filter(|(_, kept)| *kept);
    points.map(|(position, _)| (*position).into()).collect()
}

/// Compares a position with a flight from `start` to `end` at a constant speed and climb. Returns
/// the distance or the difference of the altitudes, whichever is larger.
fn error_meters(start: RecordedPosition, end: RecordedPosition, actual: RecordedPosition) -> f64 {
    let share = (actual.time - start.time) as f64 / (end.time - start.time) as f64;
    let expected = |start: f64, end: f64| start + share * (end - start);
    let position = updraft_geo::LatLon::from_degrees(
        expected(start.latitude, end.latitude),
        expected(start.longitude, end.longitude),
    );
    let actual_position = updraft_geo::LatLon::from_degrees(actual.latitude, actual.longitude);
    let ruler = CheapRuler::new(Angle::from_degrees(actual.latitude));
    let distance = ruler.distance(position, actual_position).as_meters();
    let altitude_error = (expected(start.altitude, end.altitude) - actual.altitude).abs();
    distance.max(altitude_error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_le, assert_lt, assert_ok, assert_some};
    use serde_json::json;
    use updraft_geo::CheapRuler;
    use updraft_units::Angle;

    const TIME: i64 = 1_798_189_320;

    /// Parses a record of `DD1234` with the time in seconds after `TIME`, the position in meters to
    /// the east and to the north, and the altitude of each point.
    fn track(points: impl IntoIterator<Item = (i64, f64, f64, f64)>) -> Vec<Vec<TrackPoint>> {
        let origin = updraft_geo::LatLon::from_degrees(50., 7.);
        let ruler = CheapRuler::new(Angle::from_degrees(50.));
        let points = points.into_iter().map(|(seconds, east, north, altitude)| {
            let [east, north] = [east, north].map(updraft_units::Length::from_meters);
            let position = ruler.offset(origin, east, north);
            json!({
                "time": TIME + seconds,
                "longitude": position.longitude().as_degrees(),
                "latitude": position.latitude().as_degrees(),
                "altitude": altitude,
                "ground": 100,
            })
        });
        let record = json!({ "DD1234": points.collect::<Vec<_>>() }).to_string();
        assert_ok!(parse_flight_track(
            record.as_bytes(),
            assert_ok!("DD1234".parse())
        ))
    }

    /// Returns the seconds after `TIME` of the points in each part.
    fn seconds(track: &[Vec<TrackPoint>]) -> Vec<Vec<i64>> {
        let seconds = |point: &TrackPoint| point.unix_milliseconds / 1000 - TIME;
        let part = |part: &Vec<TrackPoint>| part.iter().map(seconds).collect();
        track.iter().map(part).collect()
    }

    #[test]
    fn omits_positions_on_a_straight_line_with_a_constant_speed_and_climb() {
        let glide = (0..=600).map(|t| (t, 30. * t as f64, 0., 1500. - t as f64));
        assert_eq!(seconds(&track(glide)), [[0, 600]]);
    }

    #[test]
    fn keeps_the_change_from_a_climb_to_a_glide() {
        let altitude = |t: i64| 1000. + 2. * (300 - (t - 300).abs()) as f64;
        let straight = (0..=600).map(|t| (t, 30. * t as f64, 0., altitude(t)));
        assert_eq!(seconds(&track(straight)), [[0, 300, 600]]);
    }

    #[test]
    fn keeps_each_position_within_10_meters() {
        let circle = |t: i64| {
            let angle = t as f64 / 25. * std::f64::consts::TAU;
            let climb = 2. * t as f64 + 15. * (t as f64 / 40.).sin();
            (t, 120. * angle.sin(), 120. * angle.cos(), 1000. + climb)
        };
        let complete: Vec<_> = (0..1000).map(circle).collect();
        let reduced = track(complete.iter().copied());
        assert_lt!(reduced[0].len(), 400);

        let ruler = CheapRuler::new(Angle::from_degrees(50.));
        let origin = updraft_geo::LatLon::from_degrees(50., 7.);
        for (seconds, east, north, altitude) in complete {
            let milliseconds = (TIME + seconds) * 1000;
            let next = |point: &&[TrackPoint]| point[1].unix_milliseconds >= milliseconds;
            let line = assert_some!(reduced[0].windows(2).find(next));
            let duration = line[1].unix_milliseconds - line[0].unix_milliseconds;
            let share = (milliseconds - line[0].unix_milliseconds) as f64 / duration as f64;
            let between = |from: f64, to: f64| from + share * (to - from);

            let [from, to] = [line[0].position, line[1].position];
            let position = updraft_geo::LatLon::from_degrees(
                between(from.latitude_degrees, to.latitude_degrees),
                between(from.longitude_degrees, to.longitude_degrees),
            );
            let [east, north] = [east, north].map(updraft_units::Length::from_meters);
            let distance = ruler.distance(position, ruler.offset(origin, east, north));
            assert_le!(distance.as_meters(), 10.1);
            let line_altitude = between(line[0].altitude_msl_meters, line[1].altitude_msl_meters);
            assert_le!((line_altitude - altitude).abs(), 10.);
        }
    }

    #[test]
    fn starts_a_new_part_after_more_than_20_seconds_without_a_position() {
        let points = [0, 10, 30, 51, 100].map(|t| (t, 30. * t as f64, 0., 1000.));
        assert_eq!(seconds(&track(points)), [vec![0, 30], vec![51], vec![100]]);
    }

    #[test]
    fn ignores_invalid_positions_and_positions_that_are_not_newer() {
        let points = [
            (0, 0., 0., 1000.),
            (10, 300., 0., 1000.),
            (10, 900., 0., 1000.),
            (5, 900., 0., 1000.),
            (15, 0., 9_000_000., 1000.),
            (20, 600., 0., 1000.),
        ];
        assert_eq!(seconds(&track(points)), [[0, 20]]);
        assert_eq!(track([]), Vec::<Vec<TrackPoint>>::new());
    }

    #[test]
    fn unreadable_positions_are_missing_positions() {
        let position = |seconds: i64, altitude: Option<f64>| {
            let time = TIME + seconds;
            json!({ "time": time, "longitude": 7, "latitude": 50, "altitude": altitude })
        };
        let positions = [
            position(0, Some(1000.)),
            position(10, None),
            position(20, Some(1000.)),
            position(35, None),
            position(50, Some(1000.)),
        ];
        let record = json!({ "DD1234": positions }).to_string();
        let radio_id = assert_ok!("DD1234".parse());
        let track = assert_ok!(parse_flight_track(record.as_bytes(), radio_id));
        assert_eq!(seconds(&track), [vec![0, 20], vec![50]]);
    }

    #[test]
    fn malformed_records_do_not_panic() {
        let radio_id = assert_ok!("DD1234".parse());
        let record = r#"{"DD1234":[{"time":1798189320,"longitude":7.05,"latitude":50.05,"altitude":900,"ground":300,"enl":12},{"time":1798189321,"longitude":7.06,"latitude":50.05,"altitude":901,"ground":300}]}"#;
        assert_eq!(
            assert_ok!(parse_flight_track(record.as_bytes(), radio_id))[0].len(),
            2
        );
        for end in 0..record.len() {
            assert_err!(parse_flight_track(&record.as_bytes()[..end], radio_id));
        }
        for record in ["[]", r#"{"DD1234":{}}"#, "1", "\u{0}"] {
            assert_err!(parse_flight_track(record.as_bytes(), radio_id));
        }
        assert_ok!(parse_flight_track(b"{}", radio_id));
        for time in ["9223372036854775807", "-9223372036854775808"] {
            let extreme = record.replace("1798189321", time);
            assert_ok!(parse_flight_track(extreme.as_bytes(), radio_id));
        }
    }
}
