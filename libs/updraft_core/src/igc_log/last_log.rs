//! Reads the last IGC file of an earlier app start.

use super::file::{BLIND_FLYING, LogFix, MANUFACTURER};
use igcfile::{Policy, Reader, Record};

/// The content of the last IGC file of an earlier app start.
///
/// [`EnableIgcLog`](crate::EnableIgcLog) continues an open file with it. After a stop in flight, it
/// prevents a new file of the same flight.
#[derive(Clone, Debug)]
pub struct LastIgcLog {
    /// The `B` records in file order. At least one is a fix, but the others can be from a loss of
    /// GNSS.
    pub(super) fixes: Vec<LogFix>,
    pub(super) has_blind_flying_event: bool,
    /// Whether the line for a takeoff follows the last fix.
    pub(super) ends_with_takeoff: bool,
    /// Whether the file has no end. Otherwise the pilot stopped it.
    pub(super) is_open: bool,
}

/// The app cannot continue the file, because it has no fix in the form that the app writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the IGC file has no fix that the app can continue")]
pub struct UnusableIgcLog;

impl LastIgcLog {
    /// Whether the core continues the file. Otherwise the pilot stopped it, and it must not change.
    pub fn is_open(&self) -> bool {
        self.is_open
    }

    /// Reads the complete lines of a file. Returns `None` when the file ends with a landing or a long
    /// pause, because it does not affect the next file.
    ///
    /// A damaged line is ignored, because the other lines still show the flight.
    ///
    /// # Errors
    ///
    /// Returns an error when the file has no usable fix. This includes a file without a date, and a
    /// file whose `B` records have other extensions.
    pub fn read(text: Vec<u8>) -> Result<Option<Self>, UnusableIgcLog> {
        let mut log = Self {
            fixes: Vec::new(),
            has_blind_flying_event: false,
            ends_with_takeoff: false,
            is_open: true,
        };
        // The names in the header are UTF-8.
        let policy = Policy::strict().allow_bytes_outside_charset(true);
        for line in Reader::new(text, policy).flatten() {
            match &line.record {
                Record::B(_) => {
                    if let Some(fix) = LogFix::from_line(&line) {
                        log.fixes.push(fix);
                        log.ends_with_takeoff = false;
                    }
                }
                Record::E(event) => log.has_blind_flying_event |= event.code == BLIND_FLYING,
                Record::L(comment) if comment.source == Some(MANUFACTURER) => {
                    let text = comment.text.as_bytes();
                    if text == b"END:STOPPED" {
                        log.is_open = false;
                        break;
                    }
                    if text.starts_with(b"END:") {
                        return Ok(None);
                    }
                    log.ends_with_takeoff |= text.starts_with(b"TAKEOFF:");
                }
                _ => {}
            }
        }
        if log.fixes.iter().all(LogFix::is_gnss_lost) {
            return Err(UnusableIgcLog);
        }
        Ok(Some(log))
    }
}

#[cfg(test)]
mod tests {
    use super::super::file::{comment, extension_layout};
    use super::*;
    use crate::UtcInstant;
    use crate::connection::ExternalDeviceId;
    use crate::igc_log::{HeaderNames, IgcLogStart, IgcRecorder, IgcSerialId, IgcSource};
    use crate::ownship::{Selected, SourceId};
    use crate::time::Timestamp;
    use claims::{assert_err_eq, assert_none, assert_ok, assert_some};
    use igcfile::Writer;
    use updraft_geo::LatLon;
    use updraft_units::{EllipsoidAltitude, Length, PressureAltitude};

    /// Returns a fix after 2026-01-01T23:59:58.250Z.
    fn fix(seconds: i64, altitude: Option<f64>, pressure_altitude: Option<f64>) -> LogFix {
        let utc = UtcInstant::from_unix_milliseconds(1_767_311_998_250 + seconds * 1_000);
        let position = LatLon::from_degrees(50.123_456, -6.5);
        let altitude = altitude.map(|it| EllipsoidAltitude::new(Length::from_meters(it)));
        let pressure = pressure_altitude.map(|it| Selected {
            source: SourceId::External(ExternalDeviceId(1)),
            ingested_at: Timestamp::default(),
            value: PressureAltitude::new(Length::from_meters(it)),
        });
        let satellites = altitude.map(|_| 8);
        assert_some!(LogFix::new(utc, position, altitude, pressure, satellites))
    }

    /// Returns a record for a loss of GNSS.
    fn gnss_loss(seconds: i64) -> LogFix {
        LogFix {
            satellites: Some(0),
            ..fix(seconds, None, Some(100.))
        }
    }

    fn fixes() -> [LogFix; 4] {
        let with_engine = LogFix {
            engine_noise_level: Some(62),
            ..fix(0, None, Some(-20.))
        };
        [
            with_engine,
            fix(1, Some(200.), None).with_accuracy(Length::from_meters(5.)),
            fix(3, Some(210.), Some(100.)),
            fix(600, Some(-430.), Some(110.)),
        ]
    }

    /// Returns a file with the given lines after its header.
    fn file(records: String) -> String {
        let recorder = IgcRecorder {
            serial_id: assert_ok!(IgcSerialId::try_from("K7M2QX".to_owned())),
            app_version: "1.2.3".to_owned(),
            source: IgcSource::Navigation,
        };
        let start = IgcLogStart::new(recorder, HeaderNames::default(), None, &fixes()[0], records);
        assert_some!(start.file([], None)).text
    }

    fn text() -> String {
        file(fixes().iter().map(LogFix::line).collect())
    }

    #[test]
    fn fixes_have_all_values_of_their_lines() {
        let log = assert_some!(assert_ok!(LastIgcLog::read(text().into_bytes())));

        let expected = fixes().map(|fix| LogFix {
            pressure_altitude_source: None,
            ..fix
        });
        assert_eq!(log.fixes, expected);
        assert!(!log.has_blind_flying_event && !log.ends_with_takeoff);
    }

    #[test]
    fn only_a_takeoff_after_the_last_fix_is_at_the_end() {
        let takeoff = comment("TAKEOFF:120000");
        let [first, second, ..] = fixes().map(|fix| fix.line());
        for (records, expected) in [
            (format!("{first}{second}{takeoff}"), true),
            (format!("{first}{takeoff}{second}"), false),
        ] {
            let log = assert_some!(assert_ok!(LastIgcLog::read(file(records).into_bytes())));
            assert_eq!(log.ends_with_takeoff, expected);
        }
    }

    #[test]
    fn file_with_an_end_is_not_open() {
        for end in ["END:LANDING,120000", "END:LONG PAUSE"] {
            let text = text() + &comment(end);
            assert_none!(assert_ok!(LastIgcLog::read(text.into_bytes())));
        }
    }

    #[test]
    fn stopped_file_has_its_fixes_and_is_not_open() {
        for (end, is_open) in [("STOPPED", true), ("END:STOPPED", false)] {
            let text = text() + &comment(end);
            let log = assert_some!(assert_ok!(LastIgcLog::read(text.into_bytes())));
            assert_eq!(log.fixes.len(), 4);
            assert_eq!(log.is_open(), is_open);
        }
    }

    #[test]
    fn damaged_lines_are_ignored() {
        let damaged = [&b"\0\0\0\0\r\n"[..], b"B1200\r\n", b"\xff\xfe\r\n", b"LXUP"];
        for line in damaged {
            let text = [text().as_bytes(), line].concat();
            let log = assert_some!(assert_ok!(LastIgcLog::read(text)));
            assert_eq!(log.fixes.len(), 4);
        }
    }

    #[test]
    fn file_without_a_usable_fix_is_an_error() {
        let layout = Record::I(extension_layout());
        let mut writer = Writer::new(Vec::new());
        assert_ok!(writer.write(&layout));
        let layout = assert_ok!(String::from_utf8(writer.into_inner()));
        let recorded = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../testdata/weglide_1015312.igc"
        );

        let unusable = [
            Vec::new(),
            file(String::new()).into_bytes(),
            text().replace("HFDTE", "HFXXX").into_bytes(),
            text().replace(&layout, "").into_bytes(),
            text().replace("SIU", "XXX").into_bytes(),
            file(gnss_loss(1).line()).into_bytes(),
            text().replace("\r\n", "\n").into_bytes(),
            assert_ok!(std::fs::read(recorded)),
        ];
        for text in unusable {
            assert_err_eq!(LastIgcLog::read(text), UnusableIgcLog);
        }
    }

    #[test]
    fn cut_or_changed_text_does_not_panic() {
        let text = text().into_bytes();
        for index in 0..text.len() {
            let _ = LastIgcLog::read(text[..index].to_vec());
            for byte in [0, b'\n', b'9', b'?', 0xff] {
                let mut changed = text.clone();
                changed[index] = byte;
                let _ = LastIgcLog::read(changed);
            }
        }
    }
}
