use anyhow::{Context, Result, anyhow, ensure};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;
use time::PrimitiveDateTime;
use time::macros::format_description;
use updraft_core::{OgnReport, UtcInstant};
use updraft_geo::LatLon;
use updraft_units::{Angle, Length, MslAltitude, Speed};

#[derive(Deserialize)]
struct Location {
    id: String,
    name: Option<String>,
    /// The Unix time in seconds.
    time: i64,
    longitude: f64,
    latitude: f64,
    /// The MSL altitude in meters.
    altitude: f64,
    /// The track in degrees, from -180 to 180.
    bearing: f64,
    /// The climb in meters per second.
    vario: f64,
}

/// Parses the `Date` header of a response.
pub fn server_utc(date: &str) -> Result<UtcInstant> {
    let format = format_description!(
        "[weekday repr:short], [day] [month repr:short] [year] [hour]:[minute]:[second] GMT"
    );
    let date = PrimitiveDateTime::parse(date, format).context("Invalid `Date` header")?;
    Ok(UtcInstant::from_offset_date_time(date.assume_utc()))
}

/// Parses the JSON of a response.
///
/// # Errors
///
/// Returns an error for invalid JSON or another structure. It has only the location, because the text
/// of the original error can contain a value, such as the name of a pilot.
pub fn parse_json<'a, T: Deserialize<'a>>(name: &str, bytes: &'a [u8]) -> Result<T> {
    serde_json::from_slice(bytes).map_err(|error| {
        let (line, column) = (error.line(), error.column());
        anyhow!("Invalid {name} at line {line} column {column}")
    })
}

/// Parses each entry of a response separately and skips the unreadable ones, so that one wrong value
/// does not affect the other entries.
///
/// # Errors
///
/// Returns an error if there are entries, but none is readable. The format has probably changed then.
pub fn parse_entries<T: DeserializeOwned>(name: &str, entries: &[&RawValue]) -> Result<Vec<T>> {
    let parse = |entry: &&RawValue| serde_json::from_str(entry.get()).ok();
    let readable: Vec<T> = entries.iter().filter_map(parse).collect();
    let skipped = entries.len() - readable.len();
    if skipped > 0 {
        ensure!(!readable.is_empty(), "{name} has no readable entry");
        tracing::debug!(skipped, "Skipped unreadable entries of the {name}");
    }
    Ok(readable)
}

/// Parses the reports of a response. Skips unreadable reports, and reports without a valid address
/// or position.
///
/// # Errors
///
/// Returns an error for an invalid response, and if none of its reports is readable. A report with
/// an invalid address or position is readable.
pub fn parse_reports(bytes: &[u8]) -> Result<Vec<OgnReport>> {
    let name = "WeGlide Live response";
    let entries: Vec<&RawValue> = parse_json(name, bytes)?;
    let locations: Vec<Location> = parse_entries(name, &entries)?;
    Ok(locations.into_iter().filter_map(Location::report).collect())
}

impl Location {
    fn report(self) -> Option<OgnReport> {
        let valid =
            (-90. ..=90.).contains(&self.latitude) && (-180. ..=180.).contains(&self.longitude);
        if !valid {
            return None;
        }
        let name = self.name.map(|name| name.trim().to_owned());
        Some(OgnReport {
            radio_id: self.id.parse().ok()?,
            name: name.filter(|name| !name.is_empty()),
            utc: UtcInstant::from_unix_milliseconds(self.time.saturating_mul(1_000)),
            position: LatLon::from_degrees(self.latitude, self.longitude),
            altitude_msl: MslAltitude::new(Length::from_meters(self.altitude)),
            track: Angle::from_degrees(self.bearing),
            climb: Speed::from_meters_per_second(self.vario),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};

    const RESPONSE: &str = r#"[
        {"id":"DD1234","name":"AB","time":1797626737,"longitude":-70.5,"latitude":-33.25,"altitude":1702,"bearing":-62,"vario":-1.4},
        {"id":"3E0001","name":" ","time":1797626730,"longitude":10.5,"latitude":50,"altitude":900.5,"bearing":42,"vario":0},
        {"id":"ABC","name":"CD","time":1797626730,"longitude":10.5,"latitude":50,"altitude":900,"bearing":42,"vario":0},
        {"id":"DD0001","name":"EF","time":1797626730,"longitude":10.5,"latitude":91,"altitude":900,"bearing":42,"vario":0},
        {"id":"DD0002","time":1797626730,"longitude":181,"latitude":50,"altitude":900,"bearing":42,"vario":0}
    ]"#;

    #[test]
    fn parses_reports_and_skips_invalid_addresses_and_positions() {
        insta::assert_debug_snapshot!(assert_ok!(parse_reports(RESPONSE.as_bytes())));
        assert_eq!(assert_ok!(parse_reports(b"[]")), []);
    }

    #[test]
    fn rejects_incomplete_and_malformed_responses_without_a_panic() {
        for end in 0..RESPONSE.len() {
            assert_err!(parse_reports(&RESPONSE.as_bytes()[..end]));
        }
        for response in ["{}", "[{}]", "[1]", "\u{0}"] {
            assert_err!(parse_reports(response.as_bytes()));
        }
        let extreme = RESPONSE.replace("1797626737", "9223372036854775807");
        assert_ok!(parse_reports(extreme.as_bytes()));
    }

    #[test]
    #[tracing_test::traced_test]
    fn skips_unreadable_reports() {
        let readable = r#"{"id":"DD1234","time":1797626737,"longitude":7.5,"latitude":50.5,"altitude":900,"bearing":42,"vario":0}"#;
        let unreadable = [
            "1".into(),
            "{}".into(),
            readable.replace("900", "null"),
            readable.replace("900", r#""Jane Doe""#),
            readable.replace("900", "1e999"),
            readable.replace("}", r#","name":"\ud800"}"#),
        ];
        let expected = assert_ok!(parse_reports(format!("[{readable}]").as_bytes()));
        assert_eq!(expected.len(), 1);
        assert!(!logs_contain("Skipped"));

        for report in &unreadable {
            let response = format!("[{report},{readable}]");
            assert_eq!(assert_ok!(parse_reports(response.as_bytes())), expected);
        }
        let unreadable = unreadable.join(",");
        let response = format!("[{unreadable},{readable}]");
        assert_eq!(assert_ok!(parse_reports(response.as_bytes())), expected);
        let line = "Skipped unreadable entries of the WeGlide Live response skipped=6";
        assert!(logs_contain(line));

        let error = assert_err!(parse_reports(format!("[{unreadable}]").as_bytes()));
        let message = "WeGlide Live response has no readable entry";
        assert_eq!(error.to_string(), message);
        assert!(!logs_contain("Jane Doe"));
    }

    #[test]
    fn error_does_not_contain_a_value_of_the_response() {
        let error = assert_err!(parse_reports(br#""Jane Doe""#));
        let expected = "Invalid WeGlide Live response at line 1 column 10";
        assert_eq!(error.to_string(), expected);
    }

    #[test]
    fn parses_the_date_header() {
        let utc = assert_ok!(server_utc("Fri, 18 Dec 2026 20:45:38 GMT"));
        assert_eq!(utc.unix_milliseconds(), 1_797_626_738_000);
        assert_err!(server_utc("yesterday"));
    }
}
