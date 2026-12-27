use super::{EnteredValues, FlarmBroadcastIdentity};
use serde::Serialize;
use updraft_flarmnet::FlarmnetRecord;

/// The maximum number of characters of a competition ID in the aircraft database.
const MAX_COMPETITION_ID_LENGTH: usize = 3;

/// The origin of a received value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum ReceivedValueSource {
    /// The FLARM device of the aircraft transmitted the value.
    Broadcast,
    /// The aircraft database on the device has the value.
    Database,
    Ogn,
}

/// A value that the pilot did not enter, and its origin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ReceivedValue {
    /// The value without whitespace around it. It is never empty.
    pub text: String,
    pub source: ReceivedValueSource,
}

/// The names of a traffic target and its radio frequency, without the values from the pilot.
///
/// Each field has the value of the first source that has one, in this order:
///
/// 1. The broadcast identity
/// 2. The aircraft database
/// 3. The name from WeGlide Live, which is a competition ID with up to three characters, and a
///    registration if it is longer
///
/// Some sources have the same text as the competition ID and as the registration. Such a text
/// counts only as the competition ID with up to three characters, else only as the registration.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ReceivedValues {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub competition_id: Option<ReceivedValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub registration: Option<ReceivedValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub pilot: Option<ReceivedValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub aircraft_model: Option<ReceivedValue>,
    /// The radio frequency as text in MHz, such as `123.500`. The core does not check it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub frequency: Option<ReceivedValue>,
}

impl ReceivedValues {
    pub(super) fn new(
        broadcast: Option<&FlarmBroadcastIdentity>,
        record: Option<&FlarmnetRecord>,
        ogn_name: Option<&String>,
    ) -> Self {
        use ReceivedValueSource::{Broadcast, Database, Ogn};

        let broadcast = broadcast.cloned().unwrap_or_default();
        let record = record.cloned().unwrap_or_default();
        // WeGlide Live sends the registration as the name of a glider without a competition ID.
        let ogn_id = ogn_name.filter(|name| has_competition_id_length(name));
        let ogn_registration = ogn_name.filter(|name| !has_competition_id_length(name));

        let ids = values([
            (Broadcast, broadcast.callsign),
            (Database, Some(record.call_sign)),
            (Ogn, ogn_id.cloned()),
        ]);
        let registrations = values([
            (Broadcast, broadcast.registration),
            (Database, Some(record.registration)),
            (Ogn, ogn_registration.cloned()),
        ]);
        // Some sources repeat one of the two values in the other field.
        let competition_id = ids
            .iter()
            .find(|id| has_competition_id_length(&id.text) || !contains(&registrations, id));
        let registration = registrations
            .iter()
            .find(|value| !has_competition_id_length(&value.text) || !contains(&ids, value));

        Self {
            competition_id: competition_id.cloned(),
            registration: registration.cloned(),
            pilot: first_value([
                (Broadcast, broadcast.pilot_name),
                (Database, Some(record.pilot_name)),
            ]),
            aircraft_model: first_value([
                (Broadcast, broadcast.aircraft_type),
                (Database, Some(record.plane_type)),
            ]),
            frequency: first_value([(Database, Some(record.frequency))]),
        }
    }
}

/// The names of a traffic target and its radio frequency.
///
/// Each field has the value that the pilot entered, else the received value. A field without a
/// value is `None`, and never an empty text.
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
    /// The radio frequency as text in MHz, such as `123.500`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub frequency: Option<String>,
}

impl TrafficIdentity {
    pub(super) fn new(received: &ReceivedValues, entered: Option<&EnteredValues>) -> Self {
        let entered = entered.cloned().unwrap_or_default();
        let frequency = entered.frequency.map(|frequency| frequency.to_string());
        let first = |entered: Option<String>, received: &Option<ReceivedValue>| {
            entered.or_else(|| received.as_ref().map(|value| value.text.clone()))
        };
        Self {
            competition_id: first(entered.competition_id, &received.competition_id),
            registration: first(entered.registration, &received.registration),
            pilot: first(entered.pilot, &received.pilot),
            aircraft_model: first(entered.aircraft_model, &received.aircraft_model),
            frequency: first(frequency, &received.frequency),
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

/// Returns whether the list has the text of `value`. The comparison ignores the case of ASCII
/// letters.
fn contains(values: &[ReceivedValue], value: &ReceivedValue) -> bool {
    let mut texts = values.iter().map(|other| &other.text);
    texts.any(|text| text.eq_ignore_ascii_case(&value.text))
}

/// Returns the values that are not blank, without the whitespace around them.
fn values<const N: usize>(texts: [(ReceivedValueSource, Option<String>); N]) -> Vec<ReceivedValue> {
    let values = texts.iter().filter_map(|(source, text)| {
        let text = text.as_deref()?.trim();
        (!text.is_empty()).then(|| ReceivedValue {
            text: text.into(),
            source: *source,
        })
    });
    values.collect()
}

fn first_value<const N: usize>(
    texts: [(ReceivedValueSource, Option<String>); N],
) -> Option<ReceivedValue> {
    values(texts).into_iter().next()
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
        let received = ReceivedValues::new(broadcast.as_ref(), record.as_ref(), ogn_name.as_ref());
        [received.competition_id, received.registration]
            .map(|name| name.map_or("-".into(), |name| name.text))
    }

    #[test]
    fn the_broadcast_identity_wins_over_the_database() {
        let broadcast = broadcast("XYZ", "D-TEST");
        let record = record("DB", "D-DATA");
        let received = ReceivedValues::new(Some(&broadcast), Some(&record), Some(&"AB".into()));
        insta::assert_json_snapshot!(received, @r#"
        {
          "competitionId": {
            "text": "XYZ",
            "source": "broadcast"
          },
          "registration": {
            "text": "D-TEST",
            "source": "broadcast"
          },
          "pilot": {
            "text": "Ada Lovelace",
            "source": "broadcast"
          },
          "aircraftModel": {
            "text": "ASW 27",
            "source": "broadcast"
          },
          "frequency": {
            "text": "123.500",
            "source": "database"
          }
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
        let received = ReceivedValues::new(Some(&blank), Some(&record), Some(&"AB".into()));
        insta::assert_json_snapshot!(received, @r#"
        {
          "competitionId": {
            "text": "DB",
            "source": "database"
          },
          "registration": {
            "text": "D-DATA",
            "source": "database"
          },
          "pilot": {
            "text": "Example Pilot",
            "source": "database"
          },
          "aircraftModel": {
            "text": "LS 8",
            "source": "database"
          },
          "frequency": {
            "text": "123.500",
            "source": "database"
          }
        }
        "#);
    }

    #[test]
    fn a_target_without_a_source_has_no_values() {
        let received = ReceivedValues::new(None, None, None);
        assert_eq!(received, ReceivedValues::default());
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
