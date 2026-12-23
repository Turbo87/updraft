use anyhow::{Context, Result};
use std::path::Path;
use updraft_igc_signature::{AcceptedApp, RevokedKeys, verify};

/// The code of the operating system for a missing file. It is the same on Windows and Unix.
///
/// `ErrorKind::NotFound` also stands for a missing folder and an unavailable network share on Windows.
const FILE_NOT_FOUND: i32 = 2;

/// Checks a signed IGC file with the same rules as the command-line tool.
///
/// The file `revoked_keys` replaces the built-in list of revoked keys when it exists.
///
/// # Errors
///
/// Returns an error when the file is not valid, or when one of the two files is not readable. The
/// text of the error is the reason for the user.
pub fn check(file: &Path, revoked_keys: &Path, accepted_apps: &[AcceptedApp]) -> Result<()> {
    let replacement = read_revoked_keys(revoked_keys)?;
    let revoked_keys = replacement.as_ref().unwrap_or(RevokedKeys::built_in());
    let content = std::fs::read(file).with_context(|| failed_to_read(file))?;
    verify(&content, revoked_keys, accepted_apps)?;
    Ok(())
}

/// Returns `None` when the file does not exist.
fn read_revoked_keys(path: &Path) -> Result<Option<RevokedKeys>> {
    let json = match std::fs::read(path) {
        Err(error) if error.raw_os_error() == Some(FILE_NOT_FOUND) => return Ok(None),
        json => json.with_context(|| failed_to_read(path))?,
    };
    let keys = RevokedKeys::from_json(&json).with_context(|| failed_to_read(path))?;
    Ok(Some(keys))
}

fn failed_to_read(path: &Path) -> String {
    format!("failed to read {}", path.display())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_app::TEST_APPS;
    use claims::{assert_err, assert_ok};

    const SIGNED_FILE: &str = "../../testdata/signed_igc/online.igc";
    /// A list with the serial number of the last certificate in the signed file.
    const REVOKED_KEYS: &str = "../updraft_igc_signature/tests/revoked-keys.json";

    /// Checks a file of the test app, and returns the text for the user.
    fn check(file: &str, revoked_keys: &str) -> Result<(), String> {
        let result = super::check(file.as_ref(), revoked_keys.as_ref(), TEST_APPS);
        result.map_err(|error| format!("{error:#}"))
    }

    #[test]
    fn accepts_a_signed_file() {
        assert_ok!(check(SIGNED_FILE, "missing.json"));
    }

    #[test]
    fn a_replacement_list_can_revoke_a_key() {
        let error = assert_err!(check(SIGNED_FILE, REVOKED_KEYS));
        insta::assert_snapshot!(error, @"certificate 4: Google has revoked the certificate");
    }

    #[test]
    fn no_file_is_valid_with_an_unreadable_replacement_list() {
        let error = assert_err!(check(SIGNED_FILE, "Cargo.toml"));
        insta::assert_snapshot!(error, @"failed to read Cargo.toml: the list of revoked keys is not readable: expected value at line 1 column 2");

        // Rust cannot read a folder as a file.
        let error = assert_err!(check(SIGNED_FILE, "src"));
        assert!(error.starts_with("failed to read src: "), "{error}");
    }

    /// The folder of the DLL can be on a network share that is no longer available.
    #[cfg(windows)]
    #[test]
    fn no_file_is_valid_when_the_folder_of_the_replacement_list_is_missing() {
        let error = assert_err!(check(SIGNED_FILE, r"missing\list.json"));
        assert!(
            error.starts_with(r"failed to read missing\list.json: "),
            "{error}"
        );
    }

    #[test]
    fn gives_the_reason_for_an_invalid_file() {
        let error = assert_err!(check("Cargo.toml", "missing.json"));
        insta::assert_snapshot!(error, @"the file has no signature");

        let error = assert_err!(check("missing.igc", "missing.json"));
        assert!(error.starts_with("failed to read missing.igc: "), "{error}");
    }
}
