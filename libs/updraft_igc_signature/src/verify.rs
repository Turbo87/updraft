use crate::flight::first_valid_fix;
use crate::g_records::split_content;
use crate::signed_file::{LineError, SignedFile};
use crate::signed_text::signed_message;
use der::Decode;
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
}

/// Checks that a file obeys the rules for its lines, that the signature matches its text, and that the
/// signed text has a valid fix.
///
/// # Errors
///
/// Returns the first rule that the file breaks.
pub fn verify(file: &[u8]) -> Result<(), VerifyError> {
    let file = SignedFile::parse(file)?;
    let content = split_content(&file.content);
    let (signature, certificates) = content.map_err(|_| VerifyError::Content)?;
    let certificates = certificates.into_iter().map(Certificate::from_der);
    let certificates = certificates.collect::<Result<Vec<_>, _>>();
    let certificates = certificates.map_err(|_| VerifyError::Content)?;
    let leaf = certificates.first().ok_or(VerifyError::Content)?;
    check_signature(leaf, file.text, signature)?;
    first_valid_fix(file.text).ok_or(VerifyError::NoValidFix)?;
    Ok(())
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
    use crate::g_records;
    use crate::test_support::{OFFLINE, ONLINE, split_at_g_records};
    use claims::{assert_err_eq, assert_ok};

    #[test]
    fn accepts_real_files() {
        assert_ok!(verify(ONLINE));
        assert_ok!(verify(OFFLINE));
    }

    #[test]
    fn rejects_changed_text() {
        let file = str::from_utf8(ONLINE).unwrap();
        let line = "LXUPTAKEOFF:134623\r\n";
        for replacement in ["LXUPTAKEOFF:134624\r\n", "", &line.repeat(2)] {
            let file = file.replace(line, replacement);
            assert_err_eq!(verify(file.as_bytes()), VerifyError::Signature);
        }
    }

    #[test]
    fn accepts_unsigned_lines_before_the_signature() {
        let (text, records) = split_at_g_records(ONLINE);
        let unsigned = b"HOCIDCOMPETITIONID:AB\r\nLPLTA\r\nM01\r\nN134603\r\n";
        assert_ok!(verify(&[unsigned, text, unsigned, records].concat()));
    }

    #[test]
    fn accepts_lines_of_other_programs_after_the_signature() {
        assert_ok!(verify(&[ONLINE, b"\r\nLSTRPILOT:Zo\xeb\r\n"].concat()));
    }

    #[test]
    fn rejects_a_signed_file_with_other_line_ends() {
        let file = str::from_utf8(ONLINE).unwrap().replace('\r', "");
        let error = LineError::LineEnd;
        assert_err_eq!(
            verify(file.as_bytes()),
            VerifyError::Line { number: 1, error }
        );
    }

    #[test]
    fn rejects_the_signature_of_another_file() {
        let (online, _) = split_at_g_records(ONLINE);
        let (_, records) = split_at_g_records(OFFLINE);
        assert_err_eq!(verify(&[online, records].concat()), VerifyError::Signature);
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
            assert_err_eq!(verify(&file), VerifyError::Content);
        }

        // The key in this certificate is on the curve P-256.
        let records = g_records(signature, &certificates[1..]);
        let file = [text, records.as_bytes()].concat();
        assert_err_eq!(verify(&file), VerifyError::KeyCurve);
    }
}
