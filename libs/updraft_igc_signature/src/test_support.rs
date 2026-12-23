//! The signed files and certificates from a real phone, and helpers for tests.

use crate::AcceptedApp;
use base64::prelude::*;

/// A signed file from a phone with internet access.
pub const ONLINE: &[u8] = include_bytes!("../../../testdata/signed_igc/online.igc");
/// A signed file from a phone in airplane mode.
pub const OFFLINE: &[u8] = include_bytes!("../../../testdata/signed_igc/offline.igc");
pub const ONLINE_CHAIN: &str = include_str!("../../../testdata/signed_igc/online-chain.pem");
pub const OFFLINE_CHAIN: &str = include_str!("../../../testdata/signed_igc/offline-chain.pem");

/// The app that signed the files.
pub const TEST_APP: AcceptedApp = AcceptedApp {
    package: "aero.updraft.spike.offlinekeys",
    certificate_sha256: Some([
        0x80, 0xfd, 0x25, 0xf1, 0x8f, 0x0b, 0xbe, 0x7a, 0x16, 0x8e, 0xdc, 0xc2, 0x01, 0x76, 0x85,
        0xd9, 0xd8, 0xf2, 0xa3, 0x89, 0x46, 0xea, 0x83, 0xb9, 0x68, 0x08, 0xf1, 0xbc, 0x75, 0x11,
        0x99, 0x7b,
    ]),
    minimum_version_code: 1,
};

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
///
/// Each byte changes in 10 ways: one flipped bit, no bits, and all bits.
pub fn assert_no_panic(input: &[u8], parse: impl Fn(&[u8])) {
    for length in 0..=input.len() {
        parse(&input[..length]);
    }
    for index in 0..input.len() {
        let flipped = (0..8).map(|bit| input[index] ^ (1 << bit));
        for value in flipped.chain([0x00, 0xff]) {
            let mut changed = input.to_vec();
            changed[index] = value;
            parse(&changed);
        }
    }
}
