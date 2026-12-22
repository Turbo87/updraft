//! Reads the times of a flight from an IGC file.

use super::file::{LogFix, MANUFACTURER, line_utc};
use super::milliseconds;
use crate::UtcInstant;
use igcfile::{Line, Policy, Reader, Record};
use std::time::Duration;

const HALF_DAY: Duration = Duration::from_secs(12 * 60 * 60);
const DAY: i64 = 24 * 60 * 60 * 1_000;

/// The times of the flight in an IGC file of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IgcFlightTimes {
    /// The first takeoff, or the first fix when the file has no takeoff.
    pub takeoff: UtcInstant,
    /// The time from the takeoff to the landing that ends the file. Without this landing, it goes to
    /// the last fix.
    pub duration: Duration,
}

impl IgcFlightTimes {
    /// Reads the complete lines of a file and ignores damaged lines.
    ///
    /// Returns `None` when the file has no fix with a date.
    pub fn read(text: Vec<u8>) -> Option<Self> {
        // The reader compares each time with the latest one before it. One wrong time must not hide
        // all fixes after it. The names in the header are UTF-8.
        let policy = Policy::strict().allow_bytes_outside_charset(true);
        let policy = policy.max_backward_time_step(HALF_DAY);

        let mut fixes = None;
        let (mut takeoff, mut landing) = (None, None);
        for line in Reader::new(text, policy).flatten() {
            match &line.record {
                // GNSS can stay lost for hours after the flight.
                Record::B(_) if is_gnss_lost(&line) => {}
                Record::B(_) => {
                    if let Some(utc) = line_utc(&line) {
                        let first = fixes.map_or(utc, |(first, _)| first);
                        fixes = Some((first, utc));
                    }
                }
                Record::L(comment) if comment.source == Some(MANUFACTURER) => {
                    let text = comment.text.as_bytes();
                    let last = fixes.map(|(_, last)| last);
                    let time = |prefix: &[u8]| latest_utc(text.strip_prefix(prefix)?, last?);
                    takeoff = takeoff.or_else(|| time(b"TAKEOFF:"));
                    landing = landing.or_else(|| time(b"END:LANDING,"));
                }
                _ => {}
            }
        }
        let (first, last) = fixes?;
        let takeoff = takeoff.unwrap_or(first);
        let duration = milliseconds(takeoff, landing.unwrap_or(last));
        Some(Self {
            takeoff,
            // Only damaged times can give a negative duration.
            duration: Duration::from_millis(duration.try_into().unwrap_or(0)),
        })
    }
}

fn is_gnss_lost(line: &Line) -> bool {
    LogFix::from_line(line).is_some_and(|it| it.is_gnss_lost())
}

/// Returns the latest UTC at or before `limit` with the given `HHMMSS`.
///
/// The app writes a takeoff or a landing after the fixes that confirm it, so it is never later than
/// the last fix before its line.
fn latest_utc(time: &[u8], limit: UtcInstant) -> Option<UtcInstant> {
    let time = str::from_utf8(time).ok().filter(|it| it.len() == 6)?;
    let time: u32 = time.parse().ok()?;
    let [hour, minute, second] = [time / 10_000, time / 100 % 100, time % 100];
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let since_midnight = i64::from(hour * 3_600 + minute * 60 + second) * 1_000;
    let limit = limit.unix_milliseconds();
    let age = (limit - since_midnight).rem_euclid(DAY);
    Some(UtcInstant::from_unix_milliseconds(limit - age))
}
