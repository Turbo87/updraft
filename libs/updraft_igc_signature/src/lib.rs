//! Signatures of IGC files that Updraft writes on Android.
//!
//! The secure hardware of the phone creates one key for each file. Google certifies this key, the app,
//! and the boot state of the phone in a certificate chain. The signed file contains the signature and
//! this chain in its `G` records, so Updraft needs no secret in its source code.
//!
//! # Format
//!
//! The key signs the [signed message](signed_message()) with ECDSA on P-384 and SHA-384. This message
//! contains a hash of the signed text. The [`G` records](g_records()) follow the last line of the text.
//!
//! # Verification
//!
//! [`verify()`] checks the text, the signature, and the certificates of a file. It trusts only one root
//! of Google, and in its chains only keys from Remote Key Provisioning (RKP). A phone gets the
//! certificates of these keys from Google for some weeks. Older phones have factory keys, and some of
//! them have leaked.
//!
//! [`verify_key()`] checks the certificates of a key that has not signed a file yet. The app must create
//! each key with the challenge [`KEY_CHALLENGE`].
//!
//! The feature `cli` adds the tool `updraft_igc_signature`. It prints if a file is valid, or the first
//! rule that the file breaks. Its exit code is 0 only for a valid file.

mod app;
mod attestation;
mod certificates;
mod flight;
mod g_records;
mod revoked_keys;
mod signed_file;
mod signed_text;
#[cfg(any(test, feature = "testing"))]
mod test_chain;
#[cfg(test)]
mod test_support;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
mod verify;

#[cfg(debug_assertions)]
pub use app::DEBUG_APPS;
pub use app::{ACCEPTED_APPS, AcceptedApp};
pub use attestation::{AttestationError, KEY_CHALLENGE};
pub use certificates::CertificateError;
pub use flight::FlightEnd;
pub use g_records::g_records;
pub use revoked_keys::{InvalidRevokedKeys, RevokedKeys};
pub use signed_file::LineError;
pub use signed_text::signed_message;
pub use verify::{VerifiedFile, VerifyError, verify, verify_key};

/// The version that a verifier reports.
///
/// The environment variable `UPDRAFT_VERSION` sets it at compile time, so that a verifier can have the
/// version of the app. Without this variable, it is the version of this crate.
pub const VERSION: &str = match option_env!("UPDRAFT_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};
