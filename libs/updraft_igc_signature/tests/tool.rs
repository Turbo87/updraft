use claims::assert_some_eq;
use std::process::Command;

const SIGNED_FILE: &str = "../../testdata/signed_igc/online.igc";

/// Runs the tool and returns its exit code, standard output, and standard error.
fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_updraft_igc_signature"));
    let output = command.args(args).output().unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (
        output.status.code(),
        text(output.stdout),
        text(output.stderr),
    )
}

#[test]
fn prints_why_a_file_is_not_valid() {
    let (code, stdout, stderr) = run(&[SIGNED_FILE]);
    assert_some_eq!(code, 1);
    insta::assert_snapshot!(stdout, @r#"
    Verifier: 0.0.0
    Not valid: the app "aero.updraft.spike.offlinekeys" is not an official Updraft app
    "#);
    assert_eq!(stderr, "");
}

#[test]
fn uses_another_list_of_revoked_keys() {
    // This list has the serial number of the last certificate in the file.
    let list = "tests/revoked-keys.json";
    let (code, stdout, stderr) = run(&["--revocation-list", list, SIGNED_FILE]);
    assert_some_eq!(code, 1);
    insta::assert_snapshot!(stdout, @"
    Verifier: 0.0.0
    List of revoked keys: tests/revoked-keys.json
    Not valid: certificate 4: Google has revoked the certificate
    ");
    assert_eq!(stderr, "");
}

#[test]
fn a_file_name_is_never_a_short_option() {
    for name in ["-h.igc", "-V.igc"] {
        let (code, stdout, _) = run(&[name]);
        assert_some_eq!(code, 2);
        assert_eq!(stdout, "");
    }
    assert_some_eq!(run(&["--help"]).0, 0);
    assert_some_eq!(run(&["--version"]).0, 0);
}

#[test]
fn no_file_is_valid_with_an_unreadable_list_of_revoked_keys() {
    let (code, stdout, stderr) = run(&["--revocation-list", "Cargo.toml", SIGNED_FILE]);
    assert_some_eq!(code, 1);
    insta::assert_snapshot!(stdout, @"
    Verifier: 0.0.0
    List of revoked keys: Cargo.toml
    ");
    insta::assert_snapshot!(stderr, @"
    Error: failed to read Cargo.toml

    Caused by:
        0: the list of revoked keys is not readable
        1: expected value at line 1 column 2
    ");

    let (code, _, stderr) = run(&["--revocation-list", "missing.json", SIGNED_FILE]);
    assert_some_eq!(code, 1);
    assert!(stderr.starts_with("Error: failed to read missing.json"));
}

#[test]
fn a_missing_file_is_an_error() {
    let (code, _, stderr) = run(&["missing.igc"]);
    assert_some_eq!(code, 1);
    assert!(stderr.starts_with("Error: failed to read missing.igc"));
}
