use anyhow::{Context as _, Result};
use clap::{ArgAction, Parser};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use time::UtcDateTime;
use updraft_igc_signature::{ACCEPTED_APPS, FlightEnd, RevokedKeys, VerifiedFile, verify};

/// Check if Updraft signed an IGC file, and if the file is unchanged.
#[derive(Parser)]
#[command(version, disable_help_flag = true, disable_version_flag = true)]
struct Args {
    /// Signed IGC file.
    file: PathBuf,

    /// List of revoked keys that replaces the built-in list. The format is the one of
    /// <https://android.googleapis.com/attestation/status>.
    #[arg(long, value_name = "FILE")]
    revocation_list: Option<PathBuf>,

    // The short options are off, because a file with the name `-h.igc` would then give the exit code 0.
    /// Print help.
    #[arg(long, action = ArgAction::Help)]
    help: Option<bool>,

    /// Print version.
    #[arg(long, action = ArgAction::Version)]
    version: Option<bool>,
}

fn main() -> Result<ExitCode> {
    let args = Args::parse();
    println!("Verifier: {}", env!("CARGO_PKG_VERSION"));

    let list = args.revocation_list.as_deref();
    let revoked_keys = list.map(read_revoked_keys).transpose()?;
    let built_in = RevokedKeys::built_in();
    let revoked_keys = revoked_keys.as_ref().unwrap_or(built_in);

    let file = read(&args.file)?;
    match verify(&file, revoked_keys, ACCEPTED_APPS) {
        Ok(file) => {
            print!("{}", describe(&file));
            Ok(ExitCode::SUCCESS)
        }
        Err(error) => {
            println!("Not valid: {error}");
            Ok(ExitCode::FAILURE)
        }
    }
}

fn read(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).with_context(|| format!("failed to read {}", path.display()))
}

fn read_revoked_keys(path: &Path) -> Result<RevokedKeys> {
    println!("List of revoked keys: {}", path.display());
    let keys = RevokedKeys::from_json(&read(path)?);
    keys.with_context(|| format!("failed to read {}", path.display()))
}

fn describe(file: &VerifiedFile) -> String {
    let security_update = file.security_update;
    let security_update = security_update.map(|it| format!("{}-{:02}", it / 100, it % 100));
    let end = file.end.map(|end| match end {
        FlightEnd::Landing(time) => format!("landing at {}", format_utc(time)),
        FlightEnd::Stopped => "stopped by the pilot".to_owned(),
        FlightEnd::LongPause => "long pause".to_owned(),
    });
    let or_missing = |value: Option<String>| value.unwrap_or_else(|| "not in the file".to_owned());
    format!(
        "Valid: Updraft signed this file, and the signed part is unchanged\n\
         App: {} with the version code {}\n\
         Security update of the phone: {}\n\
         Takeoff: {}\n\
         End: {}\n",
        file.package,
        file.version_code,
        or_missing(security_update),
        or_missing(file.takeoff.map(format_utc)),
        or_missing(end),
    )
}

fn format_utc(time: UtcDateTime) -> String {
    let (hour, minute, second) = time.as_hms();
    format!("{} {hour:02}:{minute:02}:{second:02} UTC", time.date())
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::utc_datetime;

    const FILE: VerifiedFile = VerifiedFile {
        package: "aero.updraft.nightly",
        version_code: 20_270_102,
        security_update: Some(202_701),
        takeoff: Some(utc_datetime!(2027-01-03 9:46:23)),
        end: Some(FlightEnd::Landing(utc_datetime!(2027-01-03 13:07:05))),
    };

    #[test]
    fn describes_a_valid_file() {
        insta::assert_snapshot!(describe(&FILE), @"
        Valid: Updraft signed this file, and the signed part is unchanged
        App: aero.updraft.nightly with the version code 20270102
        Security update of the phone: 2027-01
        Takeoff: 2027-01-03 09:46:23 UTC
        End: landing at 2027-01-03 13:07:05 UTC
        ");
    }

    #[test]
    fn describes_a_file_without_all_values() {
        let file = VerifiedFile {
            security_update: None,
            takeoff: None,
            end: None,
            ..FILE
        };
        insta::assert_snapshot!(describe(&file), @"
        Valid: Updraft signed this file, and the signed part is unchanged
        App: aero.updraft.nightly with the version code 20270102
        Security update of the phone: not in the file
        Takeoff: not in the file
        End: not in the file
        ");

        let end = |end| {
            describe(&VerifiedFile {
                end: Some(end),
                ..FILE
            })
        };
        assert!(end(FlightEnd::Stopped).ends_with("\nEnd: stopped by the pilot\n"));
        assert!(end(FlightEnd::LongPause).ends_with("\nEnd: long pause\n"));
    }
}
