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

mod flight;
mod g_records;
mod signed_file;
mod signed_text;
#[cfg(test)]
mod test_support;
mod verify;

pub use g_records::g_records;
pub use signed_file::LineError;
pub use signed_text::signed_message;
pub use verify::{VerifyError, verify};
