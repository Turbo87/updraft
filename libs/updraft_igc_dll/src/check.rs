use anyhow::{Context, Result};
use std::path::Path;
use updraft_igc_signature::{AcceptedApp, RevokedKeys, verify};

/// Checks a signed IGC file with the same rules as the command-line tool.
///
/// # Errors
///
/// Returns an error when the file is not valid or not readable. The text of the error is the reason for
/// the user.
pub fn check(file: &Path, accepted_apps: &[AcceptedApp]) -> Result<()> {
    let content = std::fs::read(file);
    let content = content.with_context(|| format!("failed to read {}", file.display()))?;
    verify(&content, RevokedKeys::built_in(), accepted_apps)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_app::TEST_APPS;
    use claims::{assert_err, assert_ok};

    const SIGNED_FILE: &str = "../../testdata/signed_igc/online.igc";

    /// Checks a file of the test app, and returns the text for the user.
    fn check(file: &str) -> Result<(), String> {
        let result = super::check(file.as_ref(), TEST_APPS);
        result.map_err(|error| format!("{error:#}"))
    }

    #[test]
    fn accepts_a_signed_file() {
        assert_ok!(check(SIGNED_FILE));
    }

    #[test]
    fn gives_the_reason_for_an_invalid_file() {
        let error = assert_err!(check("Cargo.toml"));
        insta::assert_snapshot!(error, @"the file has no signature");

        let error = assert_err!(check("missing.igc"));
        assert!(error.starts_with("failed to read missing.igc: "), "{error}");
    }
}
