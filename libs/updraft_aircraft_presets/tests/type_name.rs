use claims::{assert_none, assert_some};
use updraft_aircraft_presets::match_type_name;

/// Returns the name of the family and the IDs of the matching presets.
#[track_caller]
fn matches(type_name: &str) -> (&'static str, Vec<&'static str>) {
    let result = assert_some!(match_type_name(type_name), "{type_name}");
    let ids = result.presets.iter().map(|preset| preset.id).collect();
    (result.family.name, ids)
}

#[test]
fn preset_names_match_without_case_and_punctuation() {
    for type_name in ["Discus 2cT", "DISCUS-2CT", "discus2ct"] {
        assert_eq!(matches(type_name), ("Discus 2", vec!["discus-2ct"]));
    }
}

#[test]
fn alternative_names_match_each_variant_that_has_them() {
    assert_eq!(matches("Arcus M-20"), ("Arcus", vec!["arcus-m"]));
    assert_eq!(
        matches("Pegase"),
        ("Pegase", vec!["pegase", "pegase-101", "pegase-101-b"])
    );
}

#[test]
fn contained_family_names_match_only_the_family() {
    assert_eq!(matches("Schempp-Hirth Ventus"), ("Ventus", vec![]));
    assert_eq!(matches("JS-3 18M RES"), ("JS3", vec![]));
    assert_eq!(matches("G102 StdAstir"), ("Astir", vec![]));
}

#[test]
fn longest_contained_family_name_has_priority() {
    assert_eq!(matches("Duo Discus WL"), ("Duo Discus", vec![]));
}

#[test]
fn types_without_a_preset_do_not_match() {
    for type_name in ["Cessna 172", "Lo 100 Zwergreiher", "", "-"] {
        assert_none!(match_type_name(type_name), "{type_name}");
    }
}
