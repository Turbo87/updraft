//! The times of the flight in the signed text.

use crate::signed_text::signed_lines;
use igcfile::{Policy, Reader, Record};
use std::time::Duration;
use time::{Time, UtcDateTime};

/// The starts of the lines that have a date or a time, and of the layout of the `B` records.
const TIMED_LINES: [&[u8]; 4] = [b"HFDTE", b"I", b"B", b"LXUP"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flight {
    pub first_fix: UtcDateTime,
    pub takeoff: Option<UtcDateTime>,
    pub end: Option<FlightEnd>,
}

/// The reason why Updraft ended the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightEnd {
    /// The glider landed at this time.
    Landing(UtcDateTime),
    /// The pilot stopped the file.
    Stopped,
    /// The time between two fixes was too long for one flight.
    LongPause,
}

impl Flight {
    /// Reads the signed lines that have a date or a time, and ignores the ones that are not valid.
    ///
    /// The date comes from the `HFDTE` line. A `B` record with an earlier time than the one before it
    /// starts the next day.
    ///
    /// Returns `None` when no valid fix has a date.
    pub fn read(text: &[u8]) -> Option<Self> {
        let is_timed = |line: &&[u8]| TIMED_LINES.iter().any(|start| line.starts_with(start));
        let lines: Vec<_> = signed_lines(text).filter(is_timed).collect();
        let policy = Policy::strict().rollover_after(Duration::ZERO);

        let (mut first_fix, mut last_record) = (None, None);
        let (mut takeoff, mut end) = (None, None);
        for line in Reader::new(lines.concat(), policy).flatten() {
            match line.record {
                Record::B(fix) => {
                    last_record = line.timestamp.and_then(|time| time.try_into().ok());
                    if fix.valid {
                        first_fix = first_fix.or(last_record);
                    }
                }
                Record::L(comment) => {
                    let text = comment.text.as_bytes();
                    let time = |time: &[u8]| latest_utc(time, last_record?);
                    if let Some(text) = text.strip_prefix(b"TAKEOFF:") {
                        takeoff = takeoff.or_else(|| time(text));
                    } else if let Some(text) = text.strip_prefix(b"END:LANDING,") {
                        end = time(text).map(FlightEnd::Landing);
                    } else if text == b"END:STOPPED" {
                        end = Some(FlightEnd::Stopped);
                    } else if text == b"END:LONG PAUSE" {
                        end = Some(FlightEnd::LongPause);
                    }
                }
                _ => {}
            }
        }
        first_fix.map(|first_fix| Self {
            first_fix,
            takeoff,
            end,
        })
    }
}

/// Returns the latest UTC at or before `limit` with the time `HHMMSS`.
///
/// Updraft writes a takeoff or a landing after the fixes that confirm it.
fn latest_utc(time: &[u8], limit: UtcDateTime) -> Option<UtcDateTime> {
    let digits: &[u8; 6] = time.try_into().ok()?;
    if !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let number = |index| (digits[index] - b'0') * 10 + digits[index + 1] - b'0';
    let time = Time::from_hms(number(0), number(2), number(4)).ok()?;
    let date = limit.date();
    let date = if time > limit.time() {
        date.previous_day()?
    } else {
        date
    };
    Some(UtcDateTime::new(date, time))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{ONLINE, assert_no_panic, split_at_g_records};
    use claims::{assert_none, assert_some, assert_some_eq};
    use time::macros::utc_datetime;

    const DATE: &str = "HFDTEDATE:231226,01\r\n";

    fn fix(time: &str, validity: char) -> String {
        format!("B{time}4430000S17000000E{validity}0042000432\r\n")
    }

    fn first_fix(text: &str) -> Option<UtcDateTime> {
        Flight::read(text.as_bytes()).map(|flight| flight.first_fix)
    }

    #[test]
    fn reads_the_times_of_a_real_file() {
        let (text, _) = split_at_g_records(ONLINE);
        let expected = Flight {
            first_fix: utc_datetime!(2026-12-23 13:46:03),
            takeoff: Some(utc_datetime!(2026-12-23 13:46:23)),
            end: Some(FlightEnd::Landing(utc_datetime!(2026-12-23 13:47:43))),
        };
        assert_some_eq!(Flight::read(text), expected);
    }

    #[test]
    fn ignores_fixes_that_are_not_valid() {
        let text = [DATE, &fix("134603", 'V'), &fix("134604", 'A')].concat();
        assert_some_eq!(first_fix(&text), utc_datetime!(2026-12-23 13:46:04));

        let text = [DATE, &fix("134603", 'V')].concat();
        assert_none!(first_fix(&text));
    }

    #[test]
    fn an_earlier_time_starts_the_next_day() {
        let text = [DATE, &fix("235959", 'V'), &fix("000000", 'A')].concat();
        assert_some_eq!(first_fix(&text), utc_datetime!(2026-12-24 0:00));

        let fixes = [fix("134604", 'V'), fix("134603", 'V'), fix("134602", 'A')];
        let text = DATE.to_owned() + &fixes.concat();
        assert_some_eq!(first_fix(&text), utc_datetime!(2026-12-25 13:46:02));
    }

    #[test]
    fn needs_a_signed_date() {
        for date in ["", "HODTEDATE:231226,01\r\n", "HFDTEDATE:321326,01\r\n"] {
            let text = date.to_owned() + &fix("134603", 'A');
            assert_none!(first_fix(&text), "{date}");
        }
    }

    #[test]
    fn reads_the_first_takeoff_and_the_last_end() {
        let read = |lines: &str| {
            let text = [DATE, &fix("235959", 'A'), &fix("000100", 'A'), lines].concat();
            let flight = assert_some!(Flight::read(text.as_bytes()));
            (flight.takeoff, flight.end)
        };
        let before_midnight = utc_datetime!(2026-12-23 23:59:30);
        let after_midnight = utc_datetime!(2026-12-24 0:00:30);

        assert_eq!(read(""), (None, None));

        let lines = "LXUPTAKEOFF:235930\r\nLXUPTAKEOFF:000030\r\nLXUPEND:LANDING,000030\r\n";
        let end = FlightEnd::Landing(after_midnight);
        assert_eq!(read(lines), (Some(before_midnight), Some(end)));

        assert_eq!(
            read("LXUPEND:STOPPED\r\n"),
            (None, Some(FlightEnd::Stopped))
        );
        let end = Some(FlightEnd::LongPause);
        assert_eq!(
            read("LXUPEND:STOPPED\r\nLXUPEND:LONG PAUSE\r\n"),
            (None, end)
        );

        // Other programs can write these lines, because they are not signed.
        assert_eq!(
            read("LPLTTAKEOFF:235930\r\nLPLTEND:STOPPED\r\n"),
            (None, None)
        );

        for time in ["", "0000", "0000300", "240000", "+00030", "00003x"] {
            let lines = format!("LXUPTAKEOFF:{time}\r\nLXUPEND:LANDING,{time}\r\n");
            assert_eq!(read(&lines), (None, None), "{time}");
        }
    }

    #[test]
    fn ignores_large_numbers_in_other_lines() {
        for offset in ["1000000", "21474836.75", "-99999999999"] {
            let zone = format!("HFTZNTIMEZONE:{offset}\r\n");
            let text = [DATE, &zone, &fix("134603", 'A')].concat();
            assert_some_eq!(first_fix(&text), utc_datetime!(2026-12-23 13:46:03));
        }
    }

    #[test]
    fn cut_or_changed_text_does_not_panic() {
        let layout = "I013638TDS\r\n";
        let fixes = fix("235959", 'V') + "B0000004430000S17000000EA0042000432123\r\n";
        let comments = "LXUPTAKEOFF:235930\r\nLXUPEND:LANDING,000030\r\n";
        let text = [DATE, layout, &fixes, comments].concat();
        assert_no_panic(text.as_bytes(), |text| _ = Flight::read(text));
    }
}
