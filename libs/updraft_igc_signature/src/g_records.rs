use base64::prelude::*;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{
        OFFLINE, OFFLINE_CHAIN, ONLINE, ONLINE_CHAIN, certificates, split_at_g_records,
    };

    #[test]
    fn writes_the_records_of_real_files() {
        for (file, chain) in [(ONLINE, ONLINE_CHAIN), (OFFLINE, OFFLINE_CHAIN)] {
            let (_, records) = split_at_g_records(file);
            let mut certificates = certificates(chain);
            // The file does not contain the root.
            certificates.pop();

            let lines = str::from_utf8(records).unwrap().lines();
            let base64: String = lines.map(|line| &line[1..]).collect();
            let content = BASE64_STANDARD.decode(base64).unwrap();
            let signature_length = content.len() - certificates.concat().len();

            let written = g_records(&content[..signature_length], &certificates);
            assert_eq!(written.as_bytes(), records);
            assert_eq!(written.lines().count(), 51);
        }
    }
}
