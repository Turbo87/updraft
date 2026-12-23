use crate::certificates::{ChainCertificate, GOOGLE_ROOT, Trust, check_chain};
use crate::flight::first_valid_fix;
use crate::g_records::split_content;
use crate::signed_file::{LineError, SignedFile};
use crate::signed_text::signed_message;
use crate::{AcceptedApp, AttestationError, CertificateError, RevokedKeys};
use der::referenced::OwnedToRef;
use p384::ecdsa::signature::Verifier;
use p384::ecdsa::{DerSignature, VerifyingKey};
use x509_cert::Certificate;

/// The first rule that a file breaks.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum VerifyError {
    /// The file has no `G` record.
    #[error("the file has no signature")]
    NotSigned,
    /// `number` counts the lines from 1.
    #[error("line {number}: {error}")]
    Line { number: usize, error: LineError },
    #[error("the `G` records are not valid Base64")]
    Base64,
    /// The `G` records do not contain a signature and at least one certificate, or they contain other
    /// bytes.
    #[error("the `G` records do not contain a signature with certificates")]
    Content,
    /// The first certificate is not for a key on the curve P-384.
    #[error("the key of the file is not a P-384 key")]
    KeyCurve,
    /// A signed line was changed, added, removed, or moved.
    #[error("the signature does not match the file")]
    Signature,
    /// The signed text has no valid fix, or no date for it.
    #[error("the file has no valid fix with a date")]
    NoValidFix,
    /// `number` counts the certificates from 1, and the first one is the certificate of the key.
    #[error("certificate {number}: {error}")]
    Certificate {
        number: usize,
        error: CertificateError,
    },
    #[error(transparent)]
    Attestation(#[from] AttestationError),
}

/// Checks a signed IGC file.
///
/// A valid file is unchanged, except for the lines that the signature does not cover. One of the
/// `accepted_apps` wrote it on a phone with a locked bootloader and unchanged Android software. Use
/// [`ACCEPTED_APPS`](crate::ACCEPTED_APPS) for the official apps.
///
/// The certificates must be valid at the time of the first valid fix, and not at the time of the
/// check. An old file thus stays valid until Google revokes one of its certificates. Use
/// [`RevokedKeys::built_in()`] when no newer list is available.
///
/// # Errors
///
/// Returns the first rule that the file breaks.
pub fn verify(
    file: &[u8],
    revoked_keys: &RevokedKeys,
    accepted_apps: &[AcceptedApp],
) -> Result<(), VerifyError> {
    let trust = Trust {
        root: &GOOGLE_ROOT,
        revoked_keys,
        accepted_apps,
    };
    verify_with(file, &trust)
}

fn verify_with(file: &[u8], trust: &Trust<'_>) -> Result<(), VerifyError> {
    let file = SignedFile::parse(file)?;
    let content = split_content(&file.content);
    let (signature, chain) = content.map_err(|_| VerifyError::Content)?;
    let chain = chain.into_iter().map(ChainCertificate::from_der);
    let chain = chain.collect::<Result<Vec<_>, _>>();
    let chain = chain.map_err(|_| VerifyError::Content)?;
    let leaf = chain.first().ok_or(VerifyError::Content)?;
    check_signature(&leaf.content, file.text, signature)?;
    let first_fix = first_valid_fix(file.text).ok_or(VerifyError::NoValidFix)?;
    check_chain(&chain, first_fix, trust)
}

/// Checks the signature of the text with the key of a certificate.
fn check_signature(
    certificate: &Certificate,
    text: &[u8],
    signature: &[u8],
) -> Result<(), VerifyError> {
    let signature = DerSignature::from_bytes(signature).map_err(|_| VerifyError::Content)?;
    let key = certificate.tbs_certificate().subject_public_key_info();
    let key = VerifyingKey::try_from(key.owned_to_ref()).map_err(|_| VerifyError::KeyCurve)?;
    let message = signed_message(text);
    key.verify(message.as_bytes(), &signature)
        .map_err(|_| VerifyError::Signature)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_chain::{TestChain, trust};
    use crate::test_support::{OFFLINE, ONLINE, TEST_APP, split_at_g_records};
    use crate::{ACCEPTED_APPS, g_records};
    use claims::{assert_err, assert_err_eq, assert_ok};

    /// Checks a file of the test app.
    fn check(file: &[u8]) -> Result<(), VerifyError> {
        verify(file, RevokedKeys::built_in(), &[TEST_APP])
    }

    #[test]
    fn accepts_real_files() {
        assert_ok!(check(ONLINE));
        assert_ok!(check(OFFLINE));
    }

    #[test]
    fn rejects_changed_text() {
        let file = str::from_utf8(ONLINE).unwrap();
        let line = "LXUPTAKEOFF:134623\r\n";
        for replacement in ["LXUPTAKEOFF:134624\r\n", "", &line.repeat(2)] {
            let file = file.replace(line, replacement);
            assert_err_eq!(check(file.as_bytes()), VerifyError::Signature);
        }
    }

    #[test]
    fn accepts_unsigned_lines_before_the_signature() {
        let (text, records) = split_at_g_records(ONLINE);
        let unsigned = b"HOCIDCOMPETITIONID:AB\r\nLPLTA\r\nM01\r\nN134603\r\n";
        assert_ok!(check(&[unsigned, text, unsigned, records].concat()));
    }

    #[test]
    fn accepts_lines_of_other_programs_after_the_signature() {
        assert_ok!(check(&[ONLINE, b"\r\nLSTRPILOT:Zo\xeb\r\n"].concat()));
    }

    #[test]
    fn rejects_a_signed_file_with_other_line_ends() {
        let file = str::from_utf8(ONLINE).unwrap().replace('\r', "");
        let error = LineError::LineEnd;
        assert_err_eq!(
            check(file.as_bytes()),
            VerifyError::Line { number: 1, error }
        );
    }

    #[test]
    fn rejects_the_signature_of_another_file() {
        let (online, _) = split_at_g_records(ONLINE);
        let (_, records) = split_at_g_records(OFFLINE);
        assert_err_eq!(check(&[online, records].concat()), VerifyError::Signature);
    }

    #[test]
    fn rejects_g_records_without_a_signature_or_a_certificate() {
        let (text, _) = split_at_g_records(ONLINE);
        let content = SignedFile::parse(ONLINE).unwrap().content;
        let (signature, certificates) = split_content(&content).unwrap();
        let cut = &certificates[3][..certificates[3].len() - 1];

        let contents = [
            g_records(&[], &certificates),
            g_records(signature, &[] as &[&[u8]]),
            g_records(signature, &[certificates[0], signature]),
            g_records(signature, &[certificates[0], cut]),
            g_records(signature, &[certificates[0], &[0]]),
        ];
        for records in contents {
            let file = [text, records.as_bytes()].concat();
            assert_err_eq!(check(&file), VerifyError::Content);
        }

        // The key in this certificate is on the curve P-256.
        let records = g_records(signature, &certificates[1..]);
        let file = [text, records.as_bytes()].concat();
        assert_err_eq!(check(&file), VerifyError::KeyCurve);
    }

    #[test]
    fn official_files_are_not_from_the_test_app() {
        let package = TEST_APP.package.to_owned();
        let error = AttestationError::UnknownApp { package };
        assert_err_eq!(
            verify(ONLINE, RevokedKeys::built_in(), ACCEPTED_APPS),
            error.into()
        );
    }

    #[test]
    fn checks_the_certificates_at_the_time_of_the_first_valid_fix() {
        let chain = TestChain::default();
        let check = |date: &str, times: [&str; 2]| {
            let [first, second] = times;
            let text = format!(
                "HFDTEDATE:{date}\r\n\
                 B{first}4430000S17000000EV0042000432\r\n\
                 B{second}4430000S17000000EA0042000432\r\n"
            );
            verify_with(&chain.sign_file(&text), &trust(&chain.root()))
        };
        // The certificates are valid from the start of 2026-12-20 to the start of 2026-12-24.
        assert_ok!(check("191226", ["235959", "000000"]));
        assert_ok!(check("231226", ["235959", "000000"]));

        let error = CertificateError::Validity;
        let error = VerifyError::Certificate { number: 4, error };
        assert_err_eq!(check("191226", ["235958", "235959"]), error);
        assert_err_eq!(check("231226", ["235959", "000001"]), error);
        assert_err_eq!(check("231296", ["120000", "120001"]), error);
    }

    #[test]
    fn needs_a_valid_fix() {
        let chain = TestChain::default();
        for text in [
            "",
            "HFDTEDATE:231226\r\n",
            "HFDTEDATE:231226\r\nB1346034430000S17000000EV0042000432\r\n",
            "B1346034430000S17000000EA0042000432\r\n",
        ] {
            let result = verify_with(&chain.sign_file(text), &trust(&chain.root()));
            assert_err_eq!(result, VerifyError::NoValidFix);
        }
    }

    #[test]
    fn cut_files_do_not_panic() {
        for length in 0..ONLINE.len() {
            assert_err!(check(&ONLINE[..length]));
        }
    }
}
