//! The signed files and certificates from a real phone, and helpers for tests.

use base64::prelude::*;

/// A signed file from a phone with internet access.
pub const ONLINE: &[u8] = include_bytes!("../../../testdata/signed_igc/online.igc");
/// A signed file from a phone in airplane mode.
pub const OFFLINE: &[u8] = include_bytes!("../../../testdata/signed_igc/offline.igc");
pub const ONLINE_CHAIN: &str = include_str!("../../../testdata/signed_igc/online-chain.pem");
pub const OFFLINE_CHAIN: &str = include_str!("../../../testdata/signed_igc/offline-chain.pem");

/// Splits a file before its first `G` record.
pub fn split_at_g_records(file: &[u8]) -> (&[u8], &[u8]) {
    let start = file.windows(3).position(|bytes| bytes == b"\r\nG");
    file.split_at(start.expect("the file has a `G` record") + 2)
}

/// Returns the DER form of each certificate in a PEM file.
pub fn certificates(pem: &str) -> Vec<Vec<u8>> {
    let lines = pem.lines().collect::<Vec<_>>();
    let certificates = lines.split(|line| line.starts_with("-----"));
    let certificates = certificates.map(|base64| base64.concat());
    let certificates = certificates.filter(|base64| !base64.is_empty());
    certificates
        .map(|base64| BASE64_STANDARD.decode(base64).unwrap())
        .collect()
}

/// Passes each cut version of `input` and each version with one changed byte to `parse`.
pub fn assert_no_panic(input: &[u8], parse: impl Fn(&[u8])) {
    for length in 0..=input.len() {
        parse(&input[..length]);
    }
    for index in 0..input.len() {
        let mut changed = input.to_vec();
        for value in 0..=u8::MAX {
            changed[index] = value;
            parse(&changed);
        }
    }
}
