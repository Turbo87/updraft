//! The ID of the key that signs an IGC file.

use super::file::comment;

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
        str::from_utf8(id).ok()?.try_into().ok()
    }

    pub(super) fn line(&self) -> String {
        comment(&format!("KEY:{}", self.0))
    }
}

impl TryFrom<&str> for IgcKeyId {
    type Error = InvalidIgcKeyId;

    /// Creates an ID from a stored text.
    ///
    /// # Errors
    ///
    /// Returns an error when the text does not have exactly 16 lowercase hexadecimal digits.
    fn try_from(id: &str) -> Result<Self, InvalidIgcKeyId> {
        let is_valid = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
        if id.len() != 16 || !id.bytes().all(is_valid) {
            return Err(InvalidIgcKeyId);
        }
        Ok(Self(id.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err_eq, assert_none, assert_ok, assert_some_eq};

    #[test]
    fn key_id_has_16_lowercase_hexadecimal_digits() {
        assert_eq!(IgcKeyId::from_random(0xab).as_str(), "00000000000000ab");
        let id = IgcKeyId::from_random(u64::MAX);
        assert_ok!(IgcKeyId::try_from(id.as_str()));
        for id in [
            "",
            "0123456789abcde",
            "0123456789abcdef0",
            "0123456789ABCDEF",
            "0123456789abcdeg",
        ] {
            assert_err_eq!(IgcKeyId::try_from(id), InvalidIgcKeyId);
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
}
