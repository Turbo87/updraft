use base64::prelude::*;
use der::{Reader as _, SliceReader};

/// The number of characters after the `G` of a full record.
const RECORD_LENGTH: usize = 75;

/// Returns the `G` records for a signature and its certificates.
///
/// `signature` is the signature of the [signed message](crate::signed_message()) in DER form.
/// `certificates` has the certificates in DER form, from the certificate of the key to the one below
/// the Google root. The file does not contain the root.
///
/// The records contain these bytes one after the other in Base64. Each record has at most 75
/// characters after the `G` and ends with CRLF. The IGC specification limits them to this length.
pub fn g_records(signature: &[u8], certificates: &[impl AsRef<[u8]>]) -> String {
    let mut content = signature.to_vec();
    for certificate in certificates {
        content.extend(certificate.as_ref());
    }
    let base64 = BASE64_STANDARD.encode(content);
    let records = base64.as_bytes().chunks(RECORD_LENGTH);
    records
        .map(|record| format!("G{}\r\n", String::from_utf8_lossy(record)))
        .collect()
}

/// Splits the content of the `G` records into the signature and the certificates.
///
/// All parts are in DER form. The signature is the first element.
pub fn split_content(content: &[u8]) -> der::Result<(&[u8], Vec<&[u8]>)> {
    let mut reader = SliceReader::new(content)?;
    let signature = reader.tlv_bytes()?;
    let mut certificates = Vec::new();
    while !reader.is_finished() {
        certificates.push(reader.tlv_bytes()?);
    }
    Ok((signature, certificates))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signed_file::SignedFile;
    use crate::test_support::{
        OFFLINE, OFFLINE_CHAIN, ONLINE, ONLINE_CHAIN, assert_no_panic, certificates,
        split_at_g_records,
    };
    use claims::{assert_err, assert_ok};

    #[test]
    fn reads_and_writes_the_records_of_real_files() {
        for (file, chain) in [(ONLINE, ONLINE_CHAIN), (OFFLINE, OFFLINE_CHAIN)] {
            let (_, records) = split_at_g_records(file);
            let mut chain = certificates(chain);
            // The file does not contain the root.
            chain.pop();

            let content = assert_ok!(SignedFile::parse(file)).content;
            let (signature, certificates) = assert_ok!(split_content(&content));
            assert_eq!(certificates, chain);

            let written = g_records(signature, &certificates);
            assert_eq!(written.as_bytes(), records);
            assert_eq!(written.lines().count(), 51);
        }
    }

    #[test]
    fn rejects_bytes_after_the_last_certificate() {
        assert_ok!(split_content(&[0x30, 0x00, 0x30, 0x00]));
        assert_err!(split_content(&[]));
        assert_err!(split_content(&[0x30, 0x00, 0x30]));
        assert_err!(split_content(&[0x30, 0x00, 0x30, 0x01]));
        // This length is longer than the content.
        assert_err!(split_content(&[0x30, 0x84, 0xff, 0xff, 0xff, 0xff]));
    }

    #[test]
    fn cut_or_changed_content_does_not_panic() {
        let content = [0x30, 0x03, 0x02, 0x01, 0x05, 0x30, 0x81, 0x80];
        assert_no_panic(&content, |content| _ = split_content(content));
    }
}
