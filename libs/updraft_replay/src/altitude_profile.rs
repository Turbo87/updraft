use crate::{Replay, ReplayEvent};
use std::time::Duration;
use updraft_nmea::{GgaFixQuality, Message};
use updraft_units::Length;

/// The largest number of intervals in a profile. Each interval has at most one point.
const MAX_INTERVALS: u32 = 1_200;

/// The shortest interval. Recorders seldom write more than one fix per second.
const MIN_INTERVAL: Duration = Duration::from_secs(1);

/// The altitudes of a complete recorded flight, with few enough points for a graph.
///
/// [`Replay::altitude_profile()`] creates it for a recorded flight.
#[derive(Clone, Debug, PartialEq)]
pub struct AltitudeProfile {
    /// The replay position of the first event with a valid GPS position, or `None` without one.
    pub first_fix: Option<Duration>,
    /// The altitudes from the first fix on, with strictly increasing replay positions.
    pub points: Vec<AltitudePoint>,
}

/// The altitude at one replay position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AltitudePoint {
    /// The replay position, which is the time since the start of the replay.
    pub at: Duration,
    /// The GPS altitude above MSL, or the pressure altitude when the GPS altitude is missing.
    pub altitude: Length,
}

/// The source of an altitude. The order is the preference for a graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AltitudeSource {
    /// The altitude above MSL of a valid GPS position.
    Gps,
    /// The pressure altitude.
    Pressure,
}

/// Returns the altitude that a message has for a graph.
pub fn altitude(message: &Message) -> Option<(AltitudeSource, Length)> {
    match message {
        Message::Gga(gga) if gga.fix_quality != GgaFixQuality::Invalid => {
            Some((AltitudeSource::Gps, gga.altitude?))
        }
        Message::Pgrmz(pgrmz) => Some((AltitudeSource::Pressure, pgrmz.altitude?)),
        _ => None,
    }
}

impl AltitudeProfile {
    /// Reduces the altitudes of a replay to one point for each interval.
    ///
    /// Each altitude has a rank. An interval uses the first altitude with its lowest rank. The
    /// positions of the altitudes must not go back. Altitudes before `first_fix` have no effect.
    ///
    /// `duration` is the position of the last event, which sets the length of the intervals.
    pub fn new<R: Ord>(
        first_fix: Option<Duration>,
        duration: Duration,
        altitudes: impl IntoIterator<Item = (R, AltitudePoint)>,
    ) -> Self {
        let interval = (duration / MAX_INTERVALS).max(MIN_INTERVAL);
        let mut points = Vec::new();
        let mut last = None;
        for (rank, point) in altitudes {
            if first_fix.is_none_or(|first_fix| point.at < first_fix) {
                continue;
            }
            let number = point.at.as_nanos() / interval.as_nanos();
            if let Some((last_number, last_rank)) = &last
                && *last_number == number
            {
                if *last_rank <= rank {
                    continue;
                }
                points.pop();
            }
            points.push(point);
            last = Some((number, rank));
        }
        Self { first_fix, points }
    }
}

impl Replay {
    /// Reads the altitudes of the flight. This parses all events.
    pub fn altitude_profile(&self) -> AltitudeProfile {
        let first_fix = self.events().iter().find(|event| event.has_fix());
        let altitudes = self.events().iter().flat_map(|event| {
            let altitudes = event.messages().filter_map(|message| altitude(&message));
            altitudes.map(|(source, altitude)| {
                let at = event.at();
                (source, AltitudePoint { at, altitude })
            })
        });
        AltitudeProfile::new(first_fix.map(ReplayEvent::at), self.duration(), altitudes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_none, assert_ok, assert_some_eq};
    use std::fmt::Write;
    use time::Date;

    fn profile(nmea: &str) -> AltitudeProfile {
        assert_ok!(Replay::from_nmea(nmea.into(), Date::MIN)).altitude_profile()
    }

    /// Returns the replay positions in seconds and the altitudes in meters.
    fn points(profile: &AltitudeProfile) -> Vec<(f64, f64)> {
        let points = profile.points.iter();
        let points = points.map(|point| (point.at.as_secs_f64(), point.altitude.as_meters()));
        points.collect()
    }

    /// Returns a valid GGA sentence at `seconds` after 12:00:00.
    fn gga(seconds: u32, altitude: &str) -> String {
        let (hours, minutes) = (12 + seconds / 3600, seconds / 60 % 60);
        let seconds = seconds % 60;
        format!(
            "$GPGGA,{hours:02}{minutes:02}{seconds:02}.00,5049.38,N,00611.16,E,1,08,1.0,{altitude},M,,M,,\r\n"
        )
    }

    #[test]
    fn starts_at_the_first_fix_and_prefers_the_gps_altitude() {
        let invalid = "$GPGGA,120000.00,,,,,0,00,,900.0,M,,M,,\r\n$PGRMZ,1000,F,1\r\n";
        let pressure = "$PGRMZ,1000,F,3\r\n";
        let nmea = [
            invalid,
            &gga(5, "200.0"),
            pressure,
            &gga(6, ""),
            pressure,
            &gga(7, ""),
            &gga(8, "210.0"),
        ];

        let profile = profile(&nmea.concat());

        assert_some_eq!(profile.first_fix, Duration::from_secs(5));
        assert_eq!(points(&profile), [(5., 200.), (6., 304.8), (8., 210.)]);
    }

    #[test]
    fn file_without_a_fix_has_no_altitudes() {
        let profile = profile("$GPRMC,120000.00,V,,,,,,,010126,,,N\r\n$PGRMZ,1000,F,1\r\n");

        assert_none!(profile.first_fix);
        assert_eq!(profile.points, []);
    }

    #[test]
    fn long_flight_has_fewer_points_at_equal_intervals() {
        let mut nmea = String::new();
        for second in 0..=7_200 {
            write!(nmea, "{}", gga(second, &format!("{second}.0"))).unwrap();
        }

        let points = points(&profile(&nmea));

        let seconds = (0..=7_200).step_by(6).map(f64::from);
        let expected: Vec<_> = seconds.map(|second| (second, second)).collect();
        assert_eq!(points, expected);
    }

    #[test]
    fn interval_without_a_gps_altitude_at_its_start_uses_a_later_one() {
        let pressure = "$PGRMZ,1000,F,3\r\n";
        let nmea = [
            gga(0, ""),
            pressure.to_owned(),
            gga(1, "200.0"),
            gga(7_200, "300.0"),
        ];

        let points = points(&profile(&nmea.concat()));

        assert_eq!(points, [(1., 200.), (7_200., 300.)]);
    }

    #[test]
    fn recorded_flights_have_a_profile() {
        let files = [
            include_str!("../../../testdata/weglide_1015312.igc"),
            include_str!("../../../testdata/weglide_1141558.igc"),
        ];
        let profiles = files.map(|igc| assert_ok!(Replay::from_igc(igc)).altitude_profile());

        let summaries = profiles.map(|profile| {
            assert_some_eq!(profile.first_fix, Duration::ZERO);
            let altitudes = profile.points.iter().map(|it| it.altitude.as_meters());
            let low = altitudes.clone().fold(f64::MAX, f64::min);
            let high = altitudes.fold(f64::MIN, f64::max);
            (profile.points.len(), low.round(), high.round())
        });
        assert_eq!(summaries, [(1_201, 750., 5_691.), (1_201, 188., 2_097.)]);
    }
}
