//! Generated keys for the tests of an app that signs files.
//!
//! Their certificates have a root of their own, so only the functions of this module accept them.
//! [`crate::verify()`] and [`crate::verify_key()`] always reject them.

use crate::certificates::Trust;
use crate::test_chain::{TestChain, TestKey, trust};
use crate::verify::{verify_key_with, verify_with};
use crate::{RevokedKeys, VerifiedFile, VerifyError};
use der::DateTime;
use std::time::Duration;
use time::UtcDateTime;
use x509_cert::time::Validity;

/// The serial number of a certificate that [`verify()`] and [`verify_key()`] reject as revoked.
const REVOKED: [u8; 5] = [0xab, 0xcd, 0xef, 0x01, 0x23];

/// A key with certificates like the ones of a phone.
pub struct TestSigningKey(TestChain);

impl TestSigningKey {
    /// Creates the key with this number. The same number gives the same key, and 0 is not possible.
    ///
    /// Its certificates are valid from 2026-01-01 to `valid_until`.
    pub fn new(number: u8, valid_until: UtcDateTime) -> Self {
        let mut chain = TestChain::default();
        chain.certificates[0].key = TestKey::P384(number);
        let valid_from = DateTime::new(2026, 1, 1, 0, 0, 0).unwrap();
        let valid_until = Duration::from_secs(valid_until.unix_timestamp() as u64);
        let valid_until = DateTime::from_unix_duration(valid_until).unwrap();
        for certificate in &mut chain.certificates {
            certificate.validity = Validity::new(valid_from.into(), valid_until.into());
        }
        Self(chain)
    }

    /// Replaces a certificate with one that Google has revoked.
    pub fn revoked(mut self) -> Self {
        self.0.certificates[1].serial = REVOKED.to_vec();
        self
    }

    /// Returns the certificates in DER form, from the one of the key to the one below the root.
    pub fn certificates(&self) -> Vec<Vec<u8>> {
        self.0.sign()
    }

    /// Returns the signature of a message in DER form.
    pub fn sign(&self, message: &str) -> Vec<u8> {
        self.0.certificates[0].key.sign(message.as_bytes())
    }
}

/// Checks a file like [`crate::verify()`], but accepts only a [`TestSigningKey`].
///
/// # Errors
///
/// Returns the first rule that the file breaks.
pub fn verify(file: &[u8]) -> Result<VerifiedFile, VerifyError> {
    with_trust(|trust| verify_with(file, trust))
}

/// Checks the certificates of a key like [`crate::verify_key()`], but accepts only a
/// [`TestSigningKey`].
///
/// # Errors
///
/// Returns the first rule that the key breaks.
pub fn verify_key(certificates: &[Vec<u8>], time: UtcDateTime) -> Result<UtcDateTime, VerifyError> {
    with_trust(|trust| verify_key_with(certificates, time, trust))
}

/// Passes the generated root and the revoked key of [`TestSigningKey::revoked()`].
fn with_trust<T>(check: impl FnOnce(&Trust<'_>) -> T) -> T {
    let root = TestChain::default().root();
    let json = br#"{"entries": {"abcdef0123": {"status": "REVOKED"}}}"#;
    let revoked_keys = RevokedKeys::from_json(json).unwrap();
    check(&Trust {
        revoked_keys: &revoked_keys,
        ..trust(&root)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ACCEPTED_APPS, CertificateError, g_records, signed_message};
    use claims::{assert_err, assert_err_eq, assert_ok, assert_ok_eq};
    use time::macros::utc_datetime;

    const TIME: UtcDateTime = utc_datetime!(2026-01-02 12:00);
    const END: UtcDateTime = utc_datetime!(2027-01-01 0:00);

    #[test]
    fn only_this_module_accepts_a_generated_key() {
        let key = TestSigningKey::new(1, END);
        let certificates = key.certificates();
        assert_ok_eq!(verify_key(&certificates, TIME), END);

        let text = "HFDTEDATE:020126\r\nB1200004430000S17000000EA0042000432\r\n";
        let signature = key.sign(&signed_message(text.as_bytes()));
        let file = text.to_owned() + &g_records(&signature, &certificates);
        assert_ok!(verify(file.as_bytes()));

        let revoked_keys = RevokedKeys::built_in();
        let real = crate::verify(file.as_bytes(), revoked_keys, ACCEPTED_APPS);
        assert_err!(real);
        let real = crate::verify_key(&certificates, TIME, revoked_keys, ACCEPTED_APPS);
        assert_err!(real);
    }

    #[test]
    fn a_revoked_key_is_rejected() {
        let certificates = TestSigningKey::new(1, END).revoked().certificates();
        let error = CertificateError::Revoked;
        let error = VerifyError::Certificate { number: 2, error };
        assert_err_eq!(verify_key(&certificates, TIME), error);
    }
}
