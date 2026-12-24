//! The key and the text for the signature of an IGC file.

use super::file::comment;
use std::str::FromStr;

/// The start of the header line that shows if the file is signed.
const SECURITY: &[u8] = b"HFFRS";

/// The header line of a signed file.
const SECURITY_OK: &[u8] = b"HFFRSSECURITY OK\r\n";

/// Identifies the key that signs one IGC file.
///
/// It has 16 lowercase hexadecimal digits. The file contains the ID, so the app finds the key again
/// after a restart. Each key has a new ID.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IgcKeyId(String);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the key ID does not have 16 lowercase hexadecimal digits")]
pub struct InvalidIgcKeyId;

impl IgcKeyId {
    /// Creates an ID from random bits. The core cannot create them itself.
    pub fn from_random(bits: u64) -> Self {
        Self(format!("{bits:016x}"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the ID when this is the line of an IGC file that contains it.
    ///
    /// The line comes before the first `B` record.
    pub fn from_line(line: &[u8]) -> Option<Self> {
        let id = line.trim_ascii_end().strip_prefix(b"LXUPKEY:")?;
        str::from_utf8(id).ok()?.parse().ok()
    }

    pub(super) fn line(&self) -> String {
        comment(&format!("KEY:{}", self.0))
    }
}

impl FromStr for IgcKeyId {
    type Err = InvalidIgcKeyId;

    /// Creates an ID from a stored text.
    ///
    /// # Errors
    ///
    /// Returns an error when the text does not have exactly 16 lowercase hexadecimal digits.
    fn from_str(id: &str) -> Result<Self, InvalidIgcKeyId> {
        let is_valid = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
        if id.len() != 16 || !id.bytes().all(is_valid) {
            return Err(InvalidIgcKeyId);
        }
        Ok(Self(id.to_owned()))
    }
}

/// Whether an IGC file has its signature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IgcSignatureState {
    /// The file has no end yet, so it cannot have a signature.
    Open,
    /// The file has an end and no signature.
    Unsigned,
    Signed,
}

impl IgcSignatureState {
    /// Reads the last line of a file. `text` can be only the end of the file, but it must contain this
    /// complete line.
    pub fn read(text: &[u8]) -> Self {
        let mut lines = text.split_inclusive(|byte| *byte == b'\n');
        match lines.next_back() {
            Some([b'G', ..]) => Self::Signed,
            Some(line) if line.starts_with(b"LXUPEND:") && line.ends_with(b"\r\n") => {
                Self::Unsigned
            }
            _ => Self::Open,
        }
    }
}

/// A complete IGC file that has a key and no signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnsignedIgcLog {
    pub key_id: IgcKeyId,
    /// The lines of the file. The header already says that the file is signed, because the signature
    /// covers this line.
    pub text: Vec<u8>,
}

impl UnsignedIgcLog {
    /// Reads a file. Returns `None` when it has no key, no end, or already a signature.
    pub fn read(text: &[u8]) -> Option<Self> {
        let lines = || text.split_inclusive(|byte| *byte == b'\n');
        let mut header = lines().take_while(|line| !line.starts_with(b"B"));
        let key_id = header.find_map(IgcKeyId::from_line)?;
        if IgcSignatureState::read(text) != IgcSignatureState::Unsigned {
            return None;
        }
        let is_security = |line: &[u8]| line.starts_with(SECURITY);
        let lines = lines().map(|line| if is_security(line) { SECURITY_OK } else { line });
        let text = lines.collect::<Vec<_>>().concat();
        Some(Self { key_id, text })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err_eq, assert_none, assert_ok, assert_some, assert_some_eq};

    const FILE: &str = "AXUPK7M2QX\r\n\
        HFFRSSECURITY SUSPECT: NOT SIGNED\r\n\
        HFALGALTGPS:ELL\r\n\
        LXUPKEY:0123456789abcdef\r\n\
        B1200005000000N00600000EV0000000000\r\n\
        LXUPEND:STOPPED\r\n";

    #[test]
    fn key_id_has_16_lowercase_hexadecimal_digits() {
        assert_eq!(IgcKeyId::from_random(0xab).as_str(), "00000000000000ab");
        let id = IgcKeyId::from_random(u64::MAX);
        assert_ok!(id.as_str().parse::<IgcKeyId>());
        for id in [
            "",
            "0123456789abcde",
            "0123456789abcdef0",
            "0123456789ABCDEF",
            "0123456789abcdeg",
        ] {
            assert_err_eq!(id.parse::<IgcKeyId>(), InvalidIgcKeyId);
        }
    }

    #[test]
    fn key_id_is_read_from_its_line() {
        let id = IgcKeyId::from_random(0x0123_4567_89ab_cdef);
        assert_eq!(id.line(), "LXUPKEY:0123456789abcdef\r\n");
        assert_some_eq!(IgcKeyId::from_line(id.line().as_bytes()), id);
        for line in [
            &b"LXUPKEY:\r\n"[..],
            b"LXXXKEY:0123456789abcdef\r\n",
            b"LXUPKEY:\xff\r\n",
        ] {
            assert_none!(IgcKeyId::from_line(line));
        }
    }

    #[test]
    fn complete_file_is_ready_for_its_signature() {
        let log = assert_some!(UnsignedIgcLog::read(FILE.as_bytes()));
        assert_eq!(log.key_id.as_str(), "0123456789abcdef");
        let expected = FILE.replace("SECURITY SUSPECT: NOT SIGNED", "SECURITY OK");
        assert_eq!(assert_ok!(String::from_utf8(log.text)), expected);
    }

    #[test]
    fn file_that_cannot_get_a_signature_is_ignored() {
        let key = "LXUPKEY:0123456789abcdef\r\n";
        let end = "LXUPEND:STOPPED\r\n";
        for text in [
            FILE.replace(key, ""),
            // Only the app writes this line, and always before the first fix.
            FILE.replace(key, "").replace(end, &format!("{key}{end}")),
            FILE.replace(end, ""),
            FILE.replace(end, "LXUPEND:STOPPED"),
            format!("{FILE}GAAAA\r\n"),
            String::new(),
        ] {
            assert_none!(UnsignedIgcLog::read(text.as_bytes()), "{text}");
        }
    }

    #[test]
    fn last_line_shows_the_state_of_the_signature() {
        for (text, expected) in [
            ("", IgcSignatureState::Open),
            ("B12\r\n", IgcSignatureState::Open),
            ("LXUPEND:STOPPED\r\nB12\r\n", IgcSignatureState::Open),
            ("LXUPEND:LANDING,12", IgcSignatureState::Open),
            ("LXUPEND:LANDING,120000\r\n", IgcSignatureState::Unsigned),
            ("LXUPEND:STOPPED\r\nGAAAA\r\n", IgcSignatureState::Signed),
        ] {
            assert_eq!(IgcSignatureState::read(text.as_bytes()), expected, "{text}");
        }
    }
}
