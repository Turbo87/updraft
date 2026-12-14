//! United FlarmNet records, JSON validation, and lookup by aircraft address or
//! registration.

use serde::de::Error as _;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// United FlarmNet fields. Missing text is represented by an empty string.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename_all = "camelCase"))]
#[serde(default, rename_all(serialize = "camelCase"))]
pub struct FlarmnetRecord {
    pub flarm_id: String,
    pub call_sign: String,
    pub registration: String,
    pub plane_type: String,
    pub pilot_name: String,
    pub airfield: String,
    pub frequency: String,
}

/// Records share one hexadecimal address namespace, as in United FlarmNet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FlarmnetDatabase {
    records: BTreeMap<u32, FlarmnetRecord>,
}

impl FlarmnetDatabase {
    /// Rejects malformed JSON, empty databases, invalid IDs, and duplicate IDs.
    pub fn from_json(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        let records: Vec<FlarmnetRecord> = serde_json::from_slice(bytes)?;
        if records.is_empty() {
            return Err(serde_json::Error::custom("FlarmNet database is empty"));
        }
        let mut database = Self::default();
        for mut record in records {
            let id = &record.flarm_id;
            if id.len() != 6 || !id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                let message = "FlarmNet ID must contain six hexadecimal digits";
                return Err(serde_json::Error::custom(message));
            }
            let id = u32::from_str_radix(id, 16).expect("Six hexadecimal digits fit in u32");
            record.flarm_id.make_ascii_uppercase();
            for text in [
                &mut record.call_sign,
                &mut record.registration,
                &mut record.plane_type,
                &mut record.pilot_name,
                &mut record.airfield,
                &mut record.frequency,
            ] {
                *text = text.trim().to_owned();
            }
            if database.records.insert(id, record).is_some() {
                let message = "FlarmNet database contains a duplicate ID";
                return Err(serde_json::Error::custom(message));
            }
        }
        Ok(database)
    }

    /// Returns whether the database has no records. Only the default database is
    /// empty, because [`Self::from_json()`] rejects an empty list.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Returns the record for a 24-bit aircraft address, or `None` if absent.
    pub fn lookup(&self, address: u32) -> Option<&FlarmnetRecord> {
        self.records.get(&address)
    }

    /// Returns the records with this registration, sorted by address.
    ///
    /// The comparison uses only letters and digits and ignores case, because
    /// FlarmNet contains both `D-1234` and `d1234`. A registration can have
    /// several records. The result is empty for a registration with less than
    /// four letters and digits. FlarmNet contains incomplete registrations such
    /// as `D` or `SP-`, and some real registrations have only four characters.
    pub fn lookup_registration(&self, registration: &str) -> impl Iterator<Item = &FlarmnetRecord> {
        let key: String = registration_key(registration).collect();
        self.records.values().filter(move |record| {
            key.len() >= MIN_REGISTRATION_LENGTH
                && registration_key(&record.registration).eq(key.chars())
        })
    }
}

/// The minimum number of letters and digits for a registration lookup.
const MIN_REGISTRATION_LENGTH: usize = 4;

/// The letters and digits of a registration in lowercase, for comparisons.
fn registration_key(registration: &str) -> impl Iterator<Item = char> {
    registration
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|character| character.to_ascii_lowercase())
}
