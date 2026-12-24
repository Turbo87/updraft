use claims::{assert_err, assert_none, assert_ok, assert_some};
use updraft_flarmnet::FlarmnetDatabase;

#[test]
fn normalizes_records_and_looks_up_addresses() {
    let json = br#"[{"flarm_id":"aBc123","call_sign":" EL ","registration":"D-TEST",
        "plane_type":"AS 33","pilot_name":"Example Pilot","airfield":"Example",
        "frequency":"123.450"}]"#;
    let database = assert_ok!(FlarmnetDatabase::from_json(json));
    let record = assert_some!(database.lookup(0xABC123));
    insta::assert_debug_snapshot!(record);
    assert_none!(database.lookup(1));
}

#[test]
fn looks_up_registrations_without_case_and_punctuation() {
    let json = br#"[
        {"flarm_id":"000001","registration":"D-1234"},
        {"flarm_id":"000002","registration":"d1234"},
        {"flarm_id":"000003","registration":"D-12345"},
        {"flarm_id":"000004","registration":"-"},
        {"flarm_id":"000005"}
    ]"#;
    let database = assert_ok!(FlarmnetDatabase::from_json(json));
    let addresses = |registration: &str| -> Vec<String> {
        let records = database.lookup_registration(registration);
        records.map(|record| record.flarm_id.clone()).collect()
    };

    for registration in ["D-1234", "d1234", " D 1234 "] {
        assert_eq!(addresses(registration), ["000001", "000002"]);
    }
    for registration in ["D-123", "", "-"] {
        assert!(addresses(registration).is_empty(), "{registration}");
    }
}

#[test]
fn ignores_registrations_with_less_than_four_characters() {
    let json = br#"[
        {"flarm_id":"000001","registration":"D"},
        {"flarm_id":"000002","registration":"D-12"},
        {"flarm_id":"000003","registration":"N826"}
    ]"#;
    let database = assert_ok!(FlarmnetDatabase::from_json(json));
    let count = |registration: &str| database.lookup_registration(registration).count();

    assert_eq!(count("D"), 0);
    assert_eq!(count("D-12"), 0);
    assert_eq!(count("N826"), 1);
}

#[test]
fn accepts_missing_fields_and_ignores_unknown_fields() {
    let json = br#"[{"flarm_id":"000001","call_sign":"  ","future_field":true}]"#;
    let database = assert_ok!(FlarmnetDatabase::from_json(json));
    insta::assert_debug_snapshot!(assert_some!(database.lookup(1)));
}

#[test]
fn rejects_invalid_databases() {
    for json in [
        "not JSON",
        "[]",
        r#"[{"flarm_id":"12345"}]"#,
        r#"[{"flarm_id":"1000000"}]"#,
        r#"[{"flarm_id":"GG0000"}]"#,
        r#"[{"flarm_id":"+00001"}]"#,
        r#"[{"call_sign":"EL"}]"#,
        r#"[{"flarm_id":"abcdef"},{"flarm_id":"ABCDEF"}]"#,
    ] {
        assert_err!(FlarmnetDatabase::from_json(json.as_bytes()), "{json}");
    }
}
