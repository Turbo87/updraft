//! Converts a debug recording for a replay.

use super::timeline::{Event, EventData, Timeline};
use crate::internal_gps::core_fix;
use serde::Deserialize;
use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::time::Duration;
use updraft_core::{Decoder, Fix, Timestamp, UtcInstant};
use updraft_debug_recording::{Dissector, InterfaceId, Packet, ReadError, Reader};
use updraft_nmea::Message;
use updraft_replay::{AltitudePoint, AltitudeProfile, AltitudeSource, altitude, has_fix};
use updraft_units::Length;

/// The reason why a debug recording has no replay.
#[derive(Debug, thiserror::Error)]
pub enum DebugRecordingError {
    #[error(transparent)]
    Read(#[from] ReadError),
    #[error("the file has no data that a replay can use")]
    NoData,
}

/// Converts the data of the external devices and the internal GPS.
///
/// The capture times give the positions. A replay of a damaged file ends at the damage, with a
/// warning in the log.
///
/// # Errors
///
/// - [`DebugRecordingError::Read`] if the file is not a debug recording, or if it has several
///   sections.
/// - [`DebugRecordingError::NoData`] if no packet is usable.
pub fn load(file: &[u8]) -> Result<(Timeline, AltitudeProfile), DebugRecordingError> {
    let mut reader = Reader::new(file)?;
    let mut sources = BTreeMap::new();
    let mut conversion = Conversion::default();
    loop {
        match reader.next_packet() {
            Ok(Some(packet)) => {
                let source = sources.entry(packet.interface).or_insert_with(|| {
                    conversion.source(packet.interface, reader.description(packet.interface))
                });
                if let Some(source) = source {
                    conversion.add(source, packet);
                }
            }
            Ok(None) => break,
            Err(error @ ReadError::SeveralSections) => return Err(error.into()),
            Err(error) => {
                tracing::warn!(?error, "Replay ends before the end of the debug recording");
                break;
            }
        }
    }
    conversion.finish().ok_or(DebugRecordingError::NoData)
}

/// The interface description that the recorder writes.
#[derive(Deserialize)]
struct Description {
    /// The position in the device list. Only external devices have it.
    position: Option<usize>,
    sensor: Option<String>,
}

/// Orders the sources like the core, with the preferred source first.
///
/// A device gets a new interface when its connection settings change. The later interface has the
/// data of the changed device, so it comes first at the same position.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Priority {
    Device(usize, Reverse<InterfaceId>),
    InternalGps,
}

enum Source {
    /// Has the index in [`Conversion::devices`].
    Device(usize, Decoder),
    InternalGps,
}

/// The GPS data that is complete with one packet.
#[derive(Default)]
struct GpsData {
    has_fix: bool,
    /// The UTC of the first valid fix with a date.
    utc: Option<UtcInstant>,
    altitudes: Vec<(AltitudeSource, Length)>,
}

impl GpsData {
    fn from_fix(fix: &Fix) -> Self {
        let altitude = fix.altitude_ellipsoid.map(|altitude| {
            let altitude = updraft_egm96::ellipsoidal_to_msl(fix.position, altitude);
            (AltitudeSource::Gps, altitude.into_inner())
        });
        Self {
            has_fix: true,
            utc: fix.fix_time,
            altitudes: altitude.into_iter().collect(),
        }
    }

    fn decode(decoder: &mut Decoder, data: &[u8]) -> Self {
        let mut gps = Self::default();
        decoder.push(data, Timestamp::default());
        while let Some((message, _)) = decoder.next_message() {
            gps.altitudes.extend(altitude(&message));
            if has_fix(&message) {
                gps.has_fix = true;
                gps.utc = gps.utc.or_else(|| dated_utc(&message));
            }
        }
        gps
    }
}

fn dated_utc(message: &Message) -> Option<UtcInstant> {
    match message {
        Message::Rmc(rmc) => UtcInstant::from_nmea_date_time(rmc.date?, rmc.utc_time?),
        _ => None,
    }
}

#[derive(Default)]
struct Conversion {
    /// The external devices in the order of their first packets.
    devices: Vec<Priority>,
    /// The capture time of the first event.
    first_capture: Option<Duration>,
    /// The UTC at position zero that the first dated fix gives.
    start: Option<UtcInstant>,
    /// Until the end of the conversion, a device is an index in `devices`.
    events: Vec<Event>,
    altitudes: Vec<((AltitudeSource, Priority), AltitudePoint)>,
}

impl Conversion {
    /// Adds the source for an interface. Returns `None` if a replay does not use it.
    fn source(&mut self, interface: InterfaceId, description: &str) -> Option<Source> {
        let description: Description = serde_json::from_str(description).ok()?;
        match (description.position, description.sensor.as_deref()) {
            (Some(position), None) => {
                let priority = Priority::Device(position, Reverse(interface));
                self.devices.push(priority);
                Some(Source::Device(self.devices.len() - 1, Decoder::default()))
            }
            (None, Some("gps")) => Some(Source::InternalGps),
            _ => None,
        }
    }

    /// Adds the event for a packet. Ignores data that normal mode discards.
    fn add(&mut self, source: &mut Source, packet: Packet) {
        let (priority, data, gps) = match (source, packet.dissector) {
            (Source::Device(device, decoder), Dissector::Nmea0183Stream) => {
                let gps = GpsData::decode(decoder, &packet.data);
                let data = EventData::Bytes {
                    device: *device,
                    bytes: packet.data.into(),
                };
                (self.devices[*device], data, gps)
            }
            (Source::InternalGps, Dissector::Json) => {
                let Ok(fix) = serde_json::from_slice(&packet.data).map(core_fix) else {
                    return;
                };
                let data = EventData::InternalGps(fix);
                (Priority::InternalGps, data, GpsData::from_fix(&fix))
            }
            _ => return,
        };
        let first = *self.first_capture.get_or_insert(packet.timestamp);
        let last = self.events.last().map_or(Duration::ZERO, |event| event.at);
        let at = packet.timestamp.saturating_sub(first).max(last);
        self.start = self.start.or_else(|| {
            let utc = gps.utc?.unix_milliseconds();
            let start = utc.saturating_sub(milliseconds(at));
            Some(UtcInstant::from_unix_milliseconds(start))
        });
        for (source, altitude) in gps.altitudes {
            let point = AltitudePoint { at, altitude };
            self.altitudes.push(((source, priority), point));
        }
        self.events.push(Event {
            at,
            data,
            has_fix: gps.has_fix,
        });
    }

    /// Returns `None` without events.
    fn finish(mut self) -> Option<(Timeline, AltitudeProfile)> {
        let first_capture = UtcInstant::from_unix_milliseconds(milliseconds(self.first_capture?));
        let rank = |device: &Priority| self.devices.iter().filter(|it| *it < device).count();
        let ranks: Vec<_> = self.devices.iter().map(rank).collect();
        for event in &mut self.events {
            if let EventData::Bytes { device, .. } = &mut event.data {
                *device = ranks[*device];
            }
        }
        let timeline = Timeline {
            start: self.start.unwrap_or(first_capture),
            devices: self.devices.len(),
            events: self.events,
        };
        let first_fix = timeline.events.iter().find(|event| event.has_fix);
        let first_fix = first_fix.map(|event| event.at);
        let profile = AltitudeProfile::new(first_fix, timeline.duration(), self.altitudes);
        Some((timeline, profile))
    }
}

fn milliseconds(duration: Duration) -> i64 {
    i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use claims::{assert_err, assert_none, assert_ok};
    use std::fmt::Write as _;
    use tracing_test::traced_test;
    use updraft_debug_recording::Writer;

    /// 2026-01-01T12:00:00Z
    const GPS_START: i64 = 1_767_268_800_000;
    /// The clock of the device was 1 h ahead of the GPS time.
    const CAPTURE_START: Duration = Duration::from_secs(1_767_272_400);

    pub const TCP_0: &str = r#"{"transport":"tcp","position":0}"#;
    pub const BLUETOOTH_1: &str = r#"{"transport":"bluetooth","position":1}"#;
    pub const INTERNAL_GPS: &str = r#"{"sensor":"gps","transport":"internal"}"#;
    const MICROPHONE: &str = r#"{"sensor":"microphone","transport":"internal"}"#;

    /// Returns a recording of packets with an interface index, a time in milliseconds, and data.
    pub fn recording(interfaces: &[&str], packets: &[(usize, u64, impl AsRef<str>)]) -> Vec<u8> {
        let mut writer = assert_ok!(Writer::new(Vec::new(), "Updraft"));
        let add = |description: &&str| assert_ok!(writer.add_interface(description));
        let ids: Vec<_> = interfaces.iter().map(add).collect();
        for (interface, at, data) in packets {
            let dissector = match interfaces[*interface].contains("internal") {
                true => Dissector::Json,
                false => Dissector::Nmea0183Stream,
            };
            let at = CAPTURE_START + Duration::from_millis(*at);
            assert_ok!(writer.write_packet(
                ids[*interface],
                at,
                dissector,
                data.as_ref().as_bytes()
            ));
        }
        assert_ok!(writer.finish())
    }

    fn rmc(second: u32) -> String {
        format!("$GPRMC,1200{second:02}.00,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,A\r\n")
    }

    fn gga(second: u32, altitude: u32) -> String {
        format!("$GPGGA,1200{second:02}.00,5049.38,N,00611.16,E,1,08,1.0,{altitude}.0,M,,M,,\r\n")
    }

    pub fn fix(second: i64) -> String {
        let utc = GPS_START + second * 1_000;
        format!(
            r#"{{"latitudeDegrees":50.8,"longitudeDegrees":6.2,"unixTimeMilliseconds":{utc},"altitudeEllipsoidMeters":247.0,"trackDegrees":null,"groundSpeedMetersPerSecond":null,"horizontalAccuracyMeters":null,"usedSatellites":null,"mock":false,"elapsedRealtimeNanos":2,"receivedAtNanos":1}}"#
        )
    }

    fn events(timeline: &Timeline) -> String {
        let mut summary = String::new();
        for Event { at, data, has_fix } in &timeline.events {
            let data = match data {
                EventData::Bytes { device, bytes } => {
                    format!("device {device} {:?}", String::from_utf8_lossy(bytes))
                }
                EventData::InternalGps(fix) => {
                    format!("internal GPS {}", fix.fix_time.unwrap().unix_milliseconds())
                }
            };
            let fix = if *has_fix { " (fix)" } else { "" };
            writeln!(summary, "{at:?} {data}{fix}").unwrap();
        }
        summary
    }

    /// Returns the start of the replay in milliseconds after the first GPS time.
    fn start(interfaces: &[&str], packets: &[(usize, u64, &str)]) -> i64 {
        let (timeline, _) = assert_ok!(load(&recording(interfaces, packets)));
        timeline.start.unix_milliseconds() - GPS_START
    }

    #[test]
    fn each_packet_becomes_one_event_of_its_source() {
        let (first, second) = (rmc(1), rmc(2));
        let file = recording(
            &[TCP_0, INTERNAL_GPS, BLUETOOTH_1],
            &[
                (0, 0, "$PFLAU,0\r\n"),
                (2, 10, &first[..30]),
                (0, 20, &second[..40]),
                (2, 30, &first[30..]),
                (1, 30, &fix(1)),
                (0, 1_000, &second[40..]),
                (0, 1_100, "noise"),
            ],
        );

        let (timeline, _) = assert_ok!(load(&file));

        assert_eq!(timeline.devices, 2);
        insta::assert_snapshot!(events(&timeline), @r#"
        0ns device 0 "$PFLAU,0\r\n"
        10ms device 1 "$GPRMC,120001.00,A,5049.38,N,0"
        20ms device 0 "$GPRMC,120002.00,A,5049.38,N,00611.16,E,"
        30ms device 1 "0611.16,E,45.0,270.0,010126,,,A\r\n" (fix)
        30ms internal GPS 1767268801000 (fix)
        1s device 0 "45.0,270.0,010126,,,A\r\n" (fix)
        1.1s device 0 "noise"
        "#);
    }

    #[test]
    fn device_position_sets_the_order_and_a_later_interface_comes_first() {
        let file = recording(
            &[BLUETOOTH_1, TCP_0, TCP_0],
            &[(0, 0, "last"), (1, 0, "second"), (2, 0, "first")],
        );

        let (timeline, _) = assert_ok!(load(&file));

        insta::assert_snapshot!(events(&timeline), @r#"
        0ns device 2 "last"
        0ns device 1 "second"
        0ns device 0 "first"
        "#);
    }

    #[test]
    fn first_dated_fix_sets_the_clock_when_its_last_packet_arrives() {
        let sentence = rmc(1);
        let (head, tail) = sentence.split_at(40);
        let invalid = sentence.replace(",A,", ",V,");
        let packets = [
            (0, 0, "$PFLAU,0"),
            (0, 1_000, &gga(0, 200)),
            (0, 2_000, &invalid),
            (0, 5_000, head),
            (0, 5_300, tail),
            (0, 6_000, &rmc(30)),
        ];
        assert_eq!(start(&[TCP_0], &packets), 1_000 - 5_300);

        let packets = [(0, 0, "$PFLAU,0"), (1, 2_000, &fix(7)), (0, 3_000, &rmc(1))];
        assert_eq!(start(&[TCP_0, INTERNAL_GPS], &packets), 7_000 - 2_000);
    }

    #[test]
    fn capture_times_set_the_clock_without_a_dated_fix() {
        let packets = [(0, 250, "$PFLAU,0"), (0, 1_000, &gga(0, 200))];
        assert_eq!(start(&[TCP_0], &packets), 3_600_000 + 250);
    }

    #[test]
    fn positions_do_not_go_back_with_the_capture_times() {
        let packets = [(0, 500, "a"), (0, 100, "b"), (0, 900, "c"), (0, 800, "d")];
        let (timeline, _) = assert_ok!(load(&recording(&[TCP_0], &packets)));

        let positions: Vec<_> = timeline.events.iter().map(|it| it.at.as_millis()).collect();
        assert_eq!(positions, [0, 0, 400, 400]);
    }

    #[test]
    fn graph_uses_the_altitude_of_the_first_source_in_each_interval() {
        let packets = [
            (0, 0, &*gga(0, 100)),
            (2, 1_000, "$PGRMZ,1000,F,3\r\n"),
            (1, 1_100, &fix(1)),
            (2, 1_200, &gga(1, 300)),
            (0, 1_300, &gga(1, 100)),
            (1, 2_000, &fix(2)),
        ];
        let interfaces = [BLUETOOTH_1, INTERNAL_GPS, TCP_0];
        let (_, profile) = assert_ok!(load(&recording(&interfaces, &packets)));

        let points = profile.points.iter();
        let points = points.map(|point| (point.at.as_millis(), point.altitude.as_meters().round()));
        // The geoid is 47 m above the ellipsoid here.
        let expected = [(0, 100.), (1_200, 300.), (2_000, 200.)];
        assert_eq!(points.collect::<Vec<_>>(), expected);
    }

    #[test]
    fn fixes_from_before_the_accuracy_and_the_mock_flag_replay() {
        let old = r#"{"latitudeDegrees":50.8,"longitudeDegrees":6.2,"unixTimeMilliseconds":1767268801000,"altitudeEllipsoidMeters":247.0,"trackDegrees":null,"groundSpeedMetersPerSecond":null,"receivedAtNanos":1}"#;

        let (timeline, _) = assert_ok!(load(&recording(&[INTERNAL_GPS], &[(0, 0, old)])));

        insta::assert_snapshot!(events(&timeline), @"0ns internal GPS 1767268801000 (fix)");
    }

    #[test]
    fn skips_unknown_sources_and_unreadable_fixes() {
        let unknown = r#"{"transport":"internal","sensor":"barometer"}"#;
        let interfaces = [MICROPHONE, unknown, "no JSON", INTERNAL_GPS, TCP_0];
        let skipped = [(0, 0, "{}"), (1, 1, "{}"), (2, 2, "$PFLAU"), (3, 3, "{}")];
        let error = assert_err!(load(&recording(&interfaces, &skipped)).map(drop));
        std::assert_matches!(error, DebugRecordingError::NoData);

        let packets = [&skipped[..], &[(4, 1_000, "$PFLAU")]].concat();
        let (timeline, profile) = assert_ok!(load(&recording(&interfaces, &packets)));
        insta::assert_snapshot!(events(&timeline), @r#"0ns device 0 "$PFLAU""#);
        assert_none!(profile.first_fix);
    }

    #[test]
    #[traced_test]
    fn damaged_file_plays_up_to_the_damage() {
        let packets = [(0, 0, "a"), (0, 1_000, "b")];
        let mut file = recording(&[TCP_0], &packets);
        file.truncate(file.len() - 8);

        let (timeline, _) = assert_ok!(load(&file));

        assert_eq!(timeline.events.len(), 2);
        assert!(logs_contain(
            "Replay ends before the end of the debug recording"
        ));
    }

    #[test]
    fn several_sections_are_an_error() {
        let file = recording(&[TCP_0], &[(0, 0, "a")]).repeat(2);
        let error = assert_err!(load(&file).map(drop));
        std::assert_matches!(error, DebugRecordingError::Read(ReadError::SeveralSections));
    }
}
