//! The rules for the certificate chain of a key.

use crate::attestation::{AttestationError, Attested, KeyDescription};
use crate::{AcceptedApp, RevokedKeys, VerifyError};
use der::asn1::AnyRef;
use der::oid::AssociatedOid;
use der::oid::db::rfc5912::{ECDSA_WITH_SHA_256, ECDSA_WITH_SHA_384};
use der::referenced::OwnedToRef;
use der::{Decode, DecodePem, Reader, SliceReader};
use p256::ecdsa::signature::Verifier;
use std::sync::LazyLock;
use time::UtcDateTime;
use x509_cert::ext::pkix::{BasicConstraints, KeyUsage};

/// The certificate `Key Attestation CA1` from Google's
/// [list of roots](https://android.googleapis.com/attestation/root).
///
/// Google signs the keys of current phones with it. The older root also signs factory keys, and some
/// of them have leaked.
pub static GOOGLE_ROOT: LazyLock<x509_cert::Certificate> = LazyLock::new(|| {
    let root = x509_cert::Certificate::from_pem(include_str!("google-root.pem"));
    root.expect("the root is a valid certificate")
});

/// The subject of the certificate below the root for keys from Remote Key Provisioning (RKP).
const RKP_SUBJECT: &str = "CN=Droid CA2,O=Google LLC";

/// The critical extensions that the verifier checks.
const KNOWN_EXTENSIONS: [der::oid::ObjectIdentifier; 3] =
    [BasicConstraints::OID, KeyUsage::OID, KeyDescription::OID];

/// What the verifier trusts.
pub struct Trust<'a> {
    pub root: &'a x509_cert::Certificate,
    pub revoked_keys: &'a RevokedKeys,
    pub accepted_apps: &'a [AcceptedApp],
}

/// A rule that one certificate breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CertificateError {
    #[error("the issuer is not the next certificate")]
    Issuer,
    #[error("the signature is not from the issuer")]
    Signature,
    #[error("Google has revoked the certificate")]
    Revoked,
    /// For a file, this is the time of its first valid fix. For a key without a file, it is the time of
    /// the check.
    #[error("the certificate was not valid at the time of its use")]
    Validity,
    /// An extension is damaged, repeated, or critical and unknown.
    #[error("the certificate has an extension that is not valid")]
    Extension,
    /// The certificate of the key cannot sign data, or it can sign other certificates. This also
    /// applies to a certificate above it that cannot sign other certificates, or not this many.
    #[error("the certificate has the wrong purpose")]
    Purpose,
    /// Google certified the key in another way, for example as a factory key.
    #[error("the key is not from Google's Remote Key Provisioning")]
    NotProvisioned,
    /// A certificate above the one of the key has an attestation. The holder of an attested key can
    /// extend its chain with a forged certificate in this way.
    #[error("the certificate has an attestation, but it is not the one of the key")]
    Attestation,
}

impl CertificateError {
    /// Adds the position of the certificate. `index` counts from 0.
    fn at(self, index: usize) -> VerifyError {
        VerifyError::Certificate {
            number: index + 1,
            error: self,
        }
    }
}

/// A certificate from the `G` records.
pub struct ChainCertificate<'a> {
    /// The part that the signature of the issuer covers, exactly as in the file.
    signed: &'a [u8],
    pub content: x509_cert::Certificate,
}

impl<'a> ChainCertificate<'a> {
    pub fn from_der(der: &'a [u8]) -> der::Result<Self> {
        let content = x509_cert::Certificate::from_der(der)?;
        let mut elements = SliceReader::new(AnyRef::from_der(der)?.value())?;
        let signed = elements.tlv_bytes()?;
        Ok(Self { signed, content })
    }

    /// Returns the last second in which the certificate is valid.
    pub fn valid_until(&self) -> UtcDateTime {
        let end = self.content.tbs_certificate().validity().not_after;
        let end = UtcDateTime::from_unix_timestamp(end.to_unix_duration().as_secs() as i64);
        end.expect("a certificate has a year up to 9999")
    }

    /// Checks the issuer, the signature, the validity period, and the extensions.
    ///
    /// `index` counts from 0, which is the certificate of the key.
    fn check(
        &self,
        index: usize,
        issuer: &x509_cert::Certificate,
        time: UtcDateTime,
    ) -> Result<(), CertificateError> {
        let certificate = self.content.tbs_certificate();
        if certificate.issuer() != issuer.tbs_certificate().subject() {
            return Err(CertificateError::Issuer);
        }
        let signature = self.check_signature(issuer);
        signature.ok_or(CertificateError::Signature)?;

        let validity = certificate.validity();
        let [start, end] =
            [validity.not_before, validity.not_after].map(|time| time.to_unix_duration().as_secs());
        let time = u64::try_from(time.unix_timestamp());
        if !time.is_ok_and(|time| (start..=end).contains(&time)) {
            return Err(CertificateError::Validity);
        }

        self.check_extensions(index)
    }

    /// Checks the purpose of the certificate, and that only the one of the key has an attestation.
    fn check_extensions(&self, index: usize) -> Result<(), CertificateError> {
        let certificate = self.content.tbs_certificate();
        for extension in certificate.extensions().into_iter().flatten() {
            if extension.critical && !KNOWN_EXTENSIONS.contains(&extension.extn_id) {
                return Err(CertificateError::Extension);
            }
            if extension.extn_id == KeyDescription::OID && index > 0 {
                return Err(CertificateError::Attestation);
            }
        }

        let constraints = certificate.get_extension::<BasicConstraints>();
        let constraints = constraints.map_err(|_| CertificateError::Extension)?;
        let is_ca = constraints.as_ref().is_some_and(|(_, it)| it.ca);
        let path_length = constraints.and_then(|(_, it)| it.path_len_constraint);

        let usage = certificate.get_extension::<KeyUsage>();
        let usage = usage.map_err(|_| CertificateError::Extension)?;
        let (_, usage) = usage.ok_or(CertificateError::Purpose)?;

        let has_purpose = if index == 0 {
            !is_ca && usage.digital_signature() && !usage.key_cert_sign()
        } else {
            // The certificate of the key does not count for the path length.
            let is_short = path_length.is_none_or(|length| index - 1 <= usize::from(length));
            is_ca && is_short && usage.key_cert_sign()
        };
        if !has_purpose {
            return Err(CertificateError::Purpose);
        }
        Ok(())
    }

    /// Returns `None` when the signature is not from the issuer, or when its algorithm is not one of
    /// the two that Google uses.
    fn check_signature(&self, issuer: &x509_cert::Certificate) -> Option<()> {
        let algorithm = self.content.signature_algorithm();
        if algorithm != self.content.tbs_certificate().signature() {
            return None;
        }
        let key = issuer.tbs_certificate().subject_public_key_info();
        let key = key.owned_to_ref();
        let signature = self.content.signature().as_bytes()?;
        match algorithm.oid {
            ECDSA_WITH_SHA_256 => {
                let key = p256::ecdsa::VerifyingKey::try_from(key).ok()?;
                let signature = p256::ecdsa::DerSignature::from_bytes(signature).ok()?;
                key.verify(self.signed, &signature).ok()
            }
            ECDSA_WITH_SHA_384 => {
                let key = p384::ecdsa::VerifyingKey::try_from(key).ok()?;
                let signature = p384::ecdsa::DerSignature::from_bytes(signature).ok()?;
                key.verify(self.signed, &signature).ok()
            }
            _ => None,
        }
    }
}

/// Checks all rules for the certificates of a key, and returns the values of its attestation.
///
/// `chain` goes from the certificate of the key to the one below the root. Each certificate must be
/// valid at `time`.
pub fn check_chain(
    chain: &[ChainCertificate<'_>],
    time: UtcDateTime,
    trust: &Trust<'_>,
) -> Result<Attested, VerifyError> {
    // The loop starts at the root, so it checks each issuer before the certificates that it signed.
    let mut issuer = trust.root;
    for (index, certificate) in chain.iter().enumerate().rev() {
        let result = certificate.check(index, issuer, time);
        result.map_err(|error| error.at(index))?;
        let serial_number = certificate.content.tbs_certificate().serial_number();
        if trust.revoked_keys.contains(serial_number) {
            return Err(CertificateError::Revoked.at(index));
        }
        issuer = &certificate.content;
    }
    if let Some(certificate) = chain.last() {
        let subject = certificate.content.tbs_certificate().subject();
        if subject.to_string() != RKP_SUBJECT {
            return Err(CertificateError::NotProvisioned.at(chain.len() - 1));
        }
    }

    // The last issuer is the certificate of the key.
    let attestation = issuer.tbs_certificate().get_extension::<KeyDescription>();
    let attestation = attestation.map_err(|_| AttestationError::Malformed)?;
    let (_, attestation) = attestation.ok_or(AttestationError::Missing)?;
    Ok(attestation.check(trust.accepted_apps)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_chain::{
        TestCertificate, TestChain, TestKey, VALIDITY, attestation, constraints, key_description,
        octets, parse, trust, usage, validity,
    };
    use crate::test_support::{
        OFFLINE_CHAIN, ONLINE_CHAIN, TEST_APP, assert_no_panic, certificates,
    };
    use claims::{assert_err, assert_err_eq, assert_ok};
    use der::asn1::ObjectIdentifier;
    use time::macros::utc_datetime;
    use x509_cert::ext::Extension;
    use x509_cert::ext::pkix::KeyUsages;

    const TIME: UtcDateTime = utc_datetime!(2026-12-23 12:00);

    fn check(chain: &TestChain) -> Result<Attested, VerifyError> {
        check_chain(&parse(&chain.sign()), TIME, &trust(&chain.root()))
    }

    #[track_caller]
    fn assert_error(chain: &TestChain, number: usize, error: CertificateError) {
        assert_err_eq!(check(chain), VerifyError::Certificate { number, error });
    }

    /// Checks one chain for each position, in which only this certificate has the change.
    #[track_caller]
    fn assert_error_at_each_position(
        error: CertificateError,
        change: impl Fn(&mut TestCertificate),
    ) {
        for index in 0..4 {
            let mut chain = TestChain::default();
            change(&mut chain.certificates[index]);
            assert_error(&chain, index + 1, error);
        }
    }

    #[test]
    fn accepts_a_correct_chain() {
        assert_ok!(check(&TestChain::default()));
    }

    #[test]
    fn accepts_the_chains_of_a_real_phone() {
        for chain in [ONLINE_CHAIN, OFFLINE_CHAIN] {
            let mut chain = certificates(chain);
            let root = chain.pop().unwrap();
            assert_eq!(
                x509_cert::Certificate::from_der(&root).unwrap(),
                *GOOGLE_ROOT
            );
            let trust = Trust {
                root: &GOOGLE_ROOT,
                revoked_keys: RevokedKeys::built_in(),
                accepted_apps: &[TEST_APP],
            };
            assert_ok!(check_chain(&parse(&chain), TIME, &trust));
        }
    }

    #[test]
    fn needs_the_name_of_the_issuer() {
        assert_error_at_each_position(CertificateError::Issuer, |it| it.issuer = Some("CN=Other"));
    }

    #[test]
    fn rejects_forged_certificates() {
        for key in [TestKey::P256(9), TestKey::P384(9)] {
            assert_error_at_each_position(CertificateError::Signature, |it| it.signer = Some(key));
        }
    }

    #[test]
    fn needs_the_same_signature_algorithm_in_both_places() {
        assert_error_at_each_position(CertificateError::Signature, |it| {
            it.signed_algorithm = Some(ObjectIdentifier::new_unwrap("1.2.3"));
        });
    }

    #[test]
    fn rejects_a_chain_with_another_root() {
        let mut chain = TestChain::default();
        let root = chain.root();
        chain.root.key = TestKey::P384(9);
        let result = check_chain(&parse(&chain.sign()), TIME, &trust(&root));
        let error = CertificateError::Signature;
        assert_err_eq!(result, VerifyError::Certificate { number: 4, error });
    }

    #[test]
    fn needs_all_certificates_in_the_correct_order() {
        let chain = TestChain::default();
        let (root, chain) = (chain.root(), chain.sign());
        for index in 0..4 {
            let mut cut = chain.clone();
            cut.remove(index);
            assert_err!(check_chain(&parse(&cut), TIME, &trust(&root)));

            let mut swapped = chain.clone();
            swapped.swap(index, (index + 1) % 4);
            assert_err!(check_chain(&parse(&swapped), TIME, &trust(&root)));
        }
        let result = check_chain(&[], TIME, &trust(&root));
        assert_err_eq!(result, AttestationError::Missing.into());
    }

    #[test]
    fn rejects_revoked_certificates() {
        let json = br#"{"entries": {"abcdef0123": {"status": "REVOKED"}}}"#;
        let revoked_keys = RevokedKeys::from_json(json).unwrap();
        for index in 0..4 {
            let mut chain = TestChain::default();
            chain.certificates[index].serial = vec![0xab, 0xcd, 0xef, 0x01, 0x23];
            assert_ok!(check(&chain));

            let root = chain.root();
            let trust = Trust {
                revoked_keys: &revoked_keys,
                ..trust(&root)
            };
            let result = check_chain(&parse(&chain.sign()), TIME, &trust);
            assert_err_eq!(result, CertificateError::Revoked.at(index));
        }
    }

    #[test]
    fn needs_certificates_that_are_valid_at_the_time() {
        let [start, end] = VALIDITY;
        for times in [
            [start, "2026-12-23T11:59:59Z"],
            ["2026-12-23T12:00:01Z", end],
        ] {
            let error = CertificateError::Validity;
            assert_error_at_each_position(error, |it| it.validity = validity(times));
        }

        let mut chain = TestChain::default();
        chain.certificates[0].validity = validity(["2026-12-23T12:00:00Z"; 2]);
        assert_ok!(check(&chain));
    }

    #[test]
    fn the_certificate_of_the_key_must_sign_only_data() {
        let sign = usage(KeyUsages::DigitalSignature);
        let certify = usage(KeyUsages::KeyCertSign);
        let both = usage(KeyUsages::DigitalSignature | KeyUsages::KeyCertSign);
        let agree = usage(KeyUsages::KeyAgreement);
        for extensions in [
            vec![sign, constraints(true, None)],
            vec![certify],
            vec![both],
            vec![agree],
            vec![],
        ] {
            let mut chain = TestChain::default();
            chain.certificates[0].extensions = extensions;
            assert_error(&chain, 1, CertificateError::Purpose);
        }
    }

    #[test]
    fn all_other_certificates_must_sign_certificates() {
        let sign = usage(KeyUsages::DigitalSignature);
        let certify = usage(KeyUsages::KeyCertSign);
        for extensions in [
            vec![certify.clone()],
            vec![certify, constraints(false, None)],
            vec![sign, constraints(true, None)],
            vec![constraints(true, None)],
            vec![],
        ] {
            for index in 1..4 {
                let mut chain = TestChain::default();
                chain.certificates[index].extensions = extensions.clone();
                assert_error(&chain, index + 1, CertificateError::Purpose);
            }
        }
    }

    #[test]
    fn limits_the_length_of_the_chain() {
        // The path length counts the certificates below this one, without the one of the key.
        for (index, length, is_valid) in [
            (1, 0, true),
            (2, 1, true),
            (2, 0, false),
            (3, 2, true),
            (3, 1, false),
        ] {
            let mut chain = TestChain::default();
            chain.certificates[index].extensions[1] = constraints(true, Some(length));
            if is_valid {
                assert_ok!(check(&chain));
            } else {
                assert_error(&chain, index + 1, CertificateError::Purpose);
            }
        }
    }

    #[test]
    fn rejects_a_chain_that_an_attested_key_extends() {
        let mut chain = TestChain::default();
        let forged = chain.certificates[0].clone();
        chain.certificates[0].key = TestKey::P384(9);
        chain.certificates.insert(0, forged);
        assert_error(&chain, 2, CertificateError::Attestation);

        // Android can also create attested keys that sign the certificates of other keys.
        let certify = usage(KeyUsages::KeyCertSign);
        let attestation = attestation(&key_description());
        chain.certificates[1].extensions = vec![certify, constraints(true, None), attestation];
        assert_error(&chain, 2, CertificateError::Attestation);

        chain.certificates[1].extensions = vec![usage(KeyUsages::DigitalSignature)];
        assert_error(&chain, 2, CertificateError::Purpose);
    }

    #[test]
    fn rejects_factory_keys() {
        let mut chain = TestChain::default();
        for subject in ["CN=0123,O=TEE", "CN=Droid CA2", "CN=Droid CA2,O=Google"] {
            chain.certificates[3].subject = subject;
            assert_error(&chain, 4, CertificateError::NotProvisioned);
        }

        // The certificate `Droid CA2` must be directly below the root.
        let mut chain = TestChain::default();
        let mut factory = chain.certificates[3].clone();
        factory.subject = "CN=0123,O=TEE";
        chain.certificates.push(factory);
        assert_error(&chain, 5, CertificateError::NotProvisioned);
    }

    #[test]
    fn rejects_unknown_critical_extensions() {
        let unknown = |critical| Extension {
            extn_id: ObjectIdentifier::new_unwrap("1.2.3"),
            critical,
            extn_value: octets(b""),
        };
        assert_error_at_each_position(CertificateError::Extension, |it| {
            it.extensions.push(unknown(true));
        });

        let mut chain = TestChain::default();
        for certificate in &mut chain.certificates {
            certificate.extensions.push(unknown(false));
        }
        assert_ok!(check(&chain));
    }

    #[test]
    fn rejects_repeated_or_damaged_extensions() {
        for (index, position) in [(0, 0), (1, 0), (1, 1), (2, 0), (2, 1), (3, 0), (3, 1)] {
            let mut chain = TestChain::default();
            let extensions = &mut chain.certificates[index].extensions;
            extensions.push(extensions[position].clone());
            assert_error(&chain, index + 1, CertificateError::Extension);

            let mut chain = TestChain::default();
            chain.certificates[index].extensions[position].extn_value = octets(&[5, 0]);
            assert_error(&chain, index + 1, CertificateError::Extension);
        }
    }

    #[test]
    fn needs_one_attestation_of_the_key() {
        let mut chain = TestChain::default();
        let extensions = &mut chain.certificates[0].extensions;
        extensions.push(extensions[1].clone());
        assert_err_eq!(check(&chain), AttestationError::Malformed.into());

        chain.certificates[0].extensions.truncate(1);
        assert_err_eq!(check(&chain), AttestationError::Missing.into());

        let chain = TestChain::with_attestation(|it| it.hardware_enforced.clear());
        assert_err_eq!(check(&chain), AttestationError::Origin.into());
    }

    #[test]
    fn cut_or_changed_certificates_do_not_panic() {
        for der in &TestChain::default().sign()[..2] {
            assert_no_panic(der, |der| {
                if let Ok(certificate) = ChainCertificate::from_der(der) {
                    _ = certificate.check_extensions(0);
                    _ = certificate.check_extensions(1);
                }
            });
        }
    }
}
