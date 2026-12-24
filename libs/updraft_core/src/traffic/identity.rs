use super::FlarmBroadcastIdentity;
use serde::Serialize;
use updraft_flarmnet::FlarmnetRecord;

/// The maximum number of characters of a competition ID in the aircraft database.
const MAX_COMPETITION_ID_LENGTH: usize = 3;

/// The names of a traffic target and other data that identifies it.
///
/// Each field has the value of the first source that has one, in this order:
///
/// 1. The broadcast identity
/// 2. The aircraft database
/// 3. The name from OGN, which is a competition ID with up to three characters, and a
///    registration if it is longer
///
/// Some sources have the same text as the competition ID and as the registration. Such a text
/// counts only as the competition ID with up to three characters, else only as the registration.
///
/// A field without a value is `None`, and never an empty text.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TrafficIdentity {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub competition_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub registration: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub pilot: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub aircraft_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub airfield: Option<String>,
    /// The radio frequency as text in MHz, such as `123.500`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub frequency: Option<String>,
    /// The ID of the target in the aircraft database, or `None` without a database record.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub flarm_id: Option<String>,
}

impl TrafficIdentity {
    pub(super) fn new(
        broadcast: Option<&FlarmBroadcastIdentity>,
        record: Option<&FlarmnetRecord>,
        ogn_name: Option<&String>,
    ) -> Self {
        let broadcast = broadcast.cloned().unwrap_or_default();
        let record = record.cloned().unwrap_or_default();
        // OGN sends the registration as the name of a glider without a competition ID.
        let ogn_id = ogn_name.filter(|name| has_competition_id_length(name));
        let ogn_registration = ogn_name.filter(|name| !has_competition_id_length(name));

        let ids = texts([broadcast.callsign, Some(record.call_sign), ogn_id.cloned()]);
        let registrations = texts([
            broadcast.registration,
            Some(record.registration),
            ogn_registration.cloned(),
        ]);
        // Some sources repeat one of the two values in the other field.
        let competition_id = ids
            .iter()
            .find(|id| has_competition_id_length(id) || !contains(&registrations, id));
        let registration = registrations
            .iter()
            .find(|text| !has_competition_id_length(text) || !contains(&ids, text));

        Self {
            competition_id: competition_id.cloned(),
            registration: registration.cloned(),
            pilot: first_text([broadcast.pilot_name, Some(record.pilot_name)]),
            aircraft_model: first_text([broadcast.aircraft_type, Some(record.plane_type)]),
            airfield: first_text([Some(record.airfield)]),
            frequency: first_text([Some(record.frequency)]),
            flarm_id: first_text([Some(record.flarm_id)]),
        }
    }

    /// Returns the competition ID, else the registration.
    pub fn name(&self) -> Option<&str> {
        self.competition_id
            .as_deref()
            .or(self.registration.as_deref())
    }
}

fn has_competition_id_length(text: &str) -> bool {
    text.chars().count() <= MAX_COMPETITION_ID_LENGTH
}

/// Returns whether the list has the text. The comparison ignores the case of ASCII letters.
fn contains(texts: &[String], text: &str) -> bool {
    texts.iter().any(|other| other.eq_ignore_ascii_case(text))
}

/// Returns the values that are not blank, without the whitespace around them.
fn texts<const N: usize>(values: [Option<String>; N]) -> Vec<String> {
    let texts = values.iter().flatten().map(|text| text.trim());
    texts
        .filter(|text| !text.is_empty())
        .map(Into::into)
        .collect()
}

fn first_text<const N: usize>(values: [Option<String>; N]) -> Option<String> {
    texts(values).into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn broadcast(callsign: &str, registration: &str) -> FlarmBroadcastIdentity {
        FlarmBroadcastIdentity {
            callsign: Some(callsign.into()),
            registration: Some(registration.into()),
            pilot_name: Some("Ada Lovelace".into()),
            aircraft_type: Some("ASW 27".into()),
        }
    }

    fn record(call_sign: &str, registration: &str) -> FlarmnetRecord {
        FlarmnetRecord {
            flarm_id: "ABC123".into(),
            call_sign: call_sign.into(),
            registration: registration.into(),
            plane_type: "LS 8".into(),
            pilot_name: "Example Pilot".into(),
            airfield: "Example Airfield".into(),
            frequency: "123.500".into(),
        }
    }

    /// Returns the competition ID and the registration, or `-` for a missing value.
    fn names(
        broadcast: Option<FlarmBroadcastIdentity>,
        record: Option<FlarmnetRecord>,
        ogn_name: Option<&str>,
    ) -> [String; 2] {
        let ogn_name = ogn_name.map(String::from);
        let identity = TrafficIdentity::new(broadcast.as_ref(), record.as_ref(), ogn_name.as_ref());
        [identity.competition_id, identity.registration].map(|name| name.unwrap_or("-".into()))
    }

    #[test]
    fn the_broadcast_identity_wins_over_the_database() {
        let broadcast = broadcast("XYZ", "D-TEST");
        let record = record("DB", "D-DATA");
        let identity = TrafficIdentity::new(Some(&broadcast), Some(&record), Some(&"AB".into()));
        insta::assert_json_snapshot!(identity, @r#"
        {
          "competitionId": "XYZ",
          "registration": "D-TEST",
          "pilot": "Ada Lovelace",
          "aircraftModel": "ASW 27",
          "airfield": "Example Airfield",
          "frequency": "123.500",
          "flarmId": "ABC123"
        }
        "#);
    }

    #[test]
    fn the_database_supplies_missing_and_blank_broadcast_values() {
        let record = record("DB", "D-DATA");
        let blank = FlarmBroadcastIdentity {
            callsign: Some(" ".into()),
            ..Default::default()
        };
        let identity = TrafficIdentity::new(Some(&blank), Some(&record), Some(&"AB".into()));
        insta::assert_json_snapshot!(identity, @r#"
        {
          "competitionId": "DB",
          "registration": "D-DATA",
          "pilot": "Example Pilot",
          "aircraftModel": "LS 8",
          "airfield": "Example Airfield",
          "frequency": "123.500",
          "flarmId": "ABC123"
        }
        "#);
    }

    #[test]
    fn a_target_without_a_source_has_no_values() {
        let identity = TrafficIdentity::new(None, None, None);
        assert_eq!(identity, TrafficIdentity::default());
    }

    #[test]
    fn values_have_no_whitespace_around_them() {
        let names = names(Some(broadcast(" XYZ ", " D-TEST")), None, None);
        assert_eq!(names, ["XYZ", "D-TEST"]);
    }

    #[test]
    fn each_name_has_its_own_first_source() {
        let registration = broadcast("", "D-TEST");
        let names = names(Some(registration), Some(record("DB", "D-DATA")), None);
        assert_eq!(names, ["DB", "D-TEST"]);
    }

    #[test]
    fn the_length_of_an_ogn_name_selects_its_field() {
        assert_eq!(names(None, None, Some("ABC")), ["ABC", "-"]);
        assert_eq!(names(None, None, Some("F-CVRG")), ["-", "F-CVRG"]);
        let registered = || Some(record("", "D-DATA"));
        assert_eq!(names(None, registered(), Some("AB")), ["AB", "D-DATA"]);
        assert_eq!(names(None, registered(), Some("F-CVRG")), ["-", "D-DATA"]);
    }

    #[test]
    fn the_length_of_a_repeated_name_selects_its_field() {
        assert_eq!(names(None, Some(record("302", "302")), None), ["302", "-"]);
        assert_eq!(names(None, Some(record("Ri", "RI")), None), ["Ri", "-"]);
        let repeated = broadcast("D-TEST", "D-TEST");
        assert_eq!(names(Some(repeated), None, None), ["-", "D-TEST"]);
        let long_callsign = broadcast("TOWPLANE", "D-TEST");
        assert_eq!(
            names(Some(long_callsign), None, None),
            ["TOWPLANE", "D-TEST"]
        );
    }

    #[test]
    fn a_repeated_name_does_not_hide_the_value_of_a_later_source() {
        let record = || Some(record("AB", "D-TEST"));
        let registration = broadcast("D-TEST", "");
        assert_eq!(names(Some(registration), record(), None), ["AB", "D-TEST"]);
        let competition_id = broadcast("", "AB");
        assert_eq!(
            names(Some(competition_id), record(), None),
            ["AB", "D-TEST"]
        );
    }
}
