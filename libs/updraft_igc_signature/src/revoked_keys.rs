use serde::Deserialize;
use serde::de::IgnoredAny;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use x509_cert::serial_number::SerialNumber;

/// The content of <https://android.googleapis.com/attestation/status>, byte for byte.
const BUILT_IN: &[u8] = include_bytes!("../revoked-keys.json");

/// Google's list of revoked attestation keys.
///
/// The list has the serial numbers of the revoked certificates. A key is also revoked when a
/// certificate above it is in the list.
#[derive(Debug)]
pub struct RevokedKeys(HashSet<String>);

/// A list of revoked keys is not readable.
#[derive(Debug, thiserror::Error)]
pub enum InvalidRevokedKeys {
    /// The file is not JSON, or it has no `entries`.
    #[error("the list of revoked keys is not readable")]
    Json(#[from] serde_json::Error),
    #[error("the list of revoked keys has the unknown serial number {0:?}")]
    SerialNumber(String),
}

#[derive(Deserialize)]
struct StatusList {
    entries: HashMap<String, IgnoredAny>,
}

impl RevokedKeys {
    /// Returns the list that this version of the library contains.
    pub fn built_in() -> &'static Self {
        static KEYS: LazyLock<RevokedKeys> = LazyLock::new(|| {
            let keys = RevokedKeys::from_json(BUILT_IN);
            keys.expect("the built-in list of revoked keys is valid")
        });
        &KEYS
    }

    /// Reads a list in the format of <https://android.googleapis.com/attestation/status>.
    ///
    /// Each entry counts, also when its status is only `SUSPENDED`.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidRevokedKeys::Json`] when `json` is not JSON or has no `entries`, and
    /// [`InvalidRevokedKeys::SerialNumber`] when an entry is not a hexadecimal number. The verifier
    /// would not find the certificate of such an entry.
    pub fn from_json(json: &[u8]) -> Result<Self, InvalidRevokedKeys> {
        let list: StatusList = serde_json::from_slice(json)?;
        let numbers = list.entries.into_keys().map(|number| {
            let is_valid = !number.is_empty() && number.bytes().all(|it| it.is_ascii_hexdigit());
            if !is_valid {
                return Err(InvalidRevokedKeys::SerialNumber(number));
            }
            Ok(normalize(&number))
        });
        numbers.collect::<Result<_, _>>().map(Self)
    }

    /// Returns whether the certificate with this serial number is in the list.
    pub(crate) fn contains(&self, serial_number: &SerialNumber) -> bool {
        let bytes = serial_number.as_bytes();
        let hexadecimal: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        if self.0.contains(&normalize(&hexadecimal)) {
            return true;
        }
        // Google's list has the serial numbers with up to 64 bits in decimal digits.
        let number = u64::from_str_radix(&hexadecimal, 16);
        number.is_ok_and(|number| self.0.contains(&number.to_string()))
    }
}

/// Returns the digits in lowercase and without zeros at the start.
fn normalize(number: &str) -> String {
    number.trim_start_matches('0').to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::assert_no_panic;
    use claims::{assert_err, assert_ok};

    fn contains(entry: &str, serial_number: &[u8]) -> bool {
        let json = format!(r#"{{"entries": {{"{entry}": {{"status": "REVOKED"}}}}}}"#);
        let keys = RevokedKeys::from_json(json.as_bytes()).unwrap();
        keys.contains(&SerialNumber::new(serial_number).unwrap())
    }

    #[test]
    fn finds_hexadecimal_serial_numbers() {
        // The first bit of this number is set, so the certificate has one more byte.
        let serial_number = [0xcc, 0x1a, 0x39, 0x1f, 0xa2, 0xd5, 0x95, 0xcd, 0x36];
        assert!(contains("cc1a391fa2d595cd36", &serial_number));
        assert!(contains("00CC1A391FA2D595CD36", &serial_number));
        assert!(!contains("cc1a391fa2d595cd37", &serial_number));
        assert!(!contains("cc1a391fa2d595cd", &serial_number));

        let serial_number = [0x0c, 0x1a, 0x39];
        assert!(contains("c1a39", &serial_number));
    }

    #[test]
    fn finds_decimal_serial_numbers() {
        let serial_number = 6_681_152_659_205_225_093_u64.to_be_bytes();
        assert!(contains("6681152659205225093", &serial_number));
        assert!(!contains("6681152659205225094", &serial_number));
        assert!(contains("18446744073709551615", &[0xff; 8]));
        assert!(!contains("18446744073709551615", &[0xff; 9]));
    }

    #[test]
    fn the_built_in_list_has_both_notations() {
        let contains = |serial_number: &[u8]| {
            let serial_number = SerialNumber::new(serial_number).unwrap();
            RevokedKeys::built_in().contains(&serial_number)
        };
        assert!(contains(
            &0x0cc1_a391_fa2d_595c_d36f_2014_4f03_666c_u128.to_be_bytes()
        ));
        assert!(contains(&6_681_152_659_205_225_093_u64.to_be_bytes()));
        // Phones use this serial number for the certificate of the key.
        assert!(!contains(&[1]));
    }

    #[test]
    fn needs_readable_entries() {
        assert_ok!(RevokedKeys::from_json(br#"{"entries": {}}"#));
        for json in [
            "",
            "{}",
            "[]",
            "null",
            r#"{"entries": null}"#,
            r#"{"entries": []}"#,
            r#"{"Entries": {}}"#,
            r#"{"entries": {}, "entries": {}}"#,
            r#"{"entries": {}} x"#,
            r#"{"entries": {"": {}}}"#,
            r#"{"entries": {"0x1a": {}}}"#,
            r#"{"entries": {"1a:2b": {}}}"#,
        ] {
            assert_err!(RevokedKeys::from_json(json.as_bytes()), "{json}");
        }
    }

    #[test]
    fn cut_or_changed_lists_do_not_panic() {
        let json = br#"{"entries": {"1a": {"status": "REVOKED", "reason": "KEY_COMPROMISE"}}}"#;
        assert_no_panic(json, |json| _ = RevokedKeys::from_json(json));
    }
}
