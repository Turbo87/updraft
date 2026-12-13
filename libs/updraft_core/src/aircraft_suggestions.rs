use crate::RadioId;
use serde::Serialize;
use std::collections::HashSet;
use updraft_aircraft_presets::{FAMILIES, Family, Preset, match_type_name};
use updraft_flarmnet::{FlarmnetDatabase, FlarmnetRecord};

/// An aircraft family and its variants, for the selection of a preset.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AircraftPresetFamily {
    pub name: &'static str,
    pub presets: Vec<AircraftPreset>,
}

/// One variant of an [`AircraftPresetFamily`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AircraftPreset {
    pub id: &'static str,
    pub name: &'static str,
    /// Other names that a search also finds.
    pub alternative_names: &'static [&'static str],
    pub configurations: Vec<AircraftPresetConfiguration>,
}

/// One state of the wing of an [`AircraftPreset`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AircraftPresetConfiguration {
    pub id: &'static str,
    /// The name, or `null` if the preset does not name its only configuration.
    pub name: Option<&'static str>,
}

impl AircraftPresetFamily {
    /// Returns all built-in families in the order of the preset catalog.
    pub fn all() -> impl Iterator<Item = Self> {
        FAMILIES.iter().map(|family| Self {
            name: family.name,
            presets: family.presets.iter().map(AircraftPreset::from).collect(),
        })
    }
}

impl From<&'static Preset> for AircraftPreset {
    fn from(preset: &'static Preset) -> Self {
        let configurations = preset.configurations.iter();
        Self {
            id: preset.id,
            name: preset.name,
            alternative_names: preset.alternative_names,
            configurations: configurations
                .map(|configuration| AircraftPresetConfiguration {
                    id: configuration.id,
                    name: configuration.name,
                })
                .collect(),
        }
    }
}

/// The values that FlarmNet suggests for an aircraft with a known registration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AircraftSuggestions {
    /// Whether the device has a FlarmNet database. Without one, missing records
    /// do not mean that FlarmNet has no entry for the registration.
    pub database_available: bool,
    pub records: Vec<AircraftSuggestionRecord>,
    /// The IDs of all presets of the families that match a type in the records.
    /// The variants that match the spelling come first.
    pub preset_ids: Vec<&'static str>,
    /// The types in the records that match no family.
    pub unknown_types: Vec<String>,
}

/// One FlarmNet record for the registration of an aircraft.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AircraftSuggestionRecord {
    pub radio_id: RadioId,
    pub competition_id: Option<String>,
    pub type_name: Option<String>,
}

impl AircraftSuggestions {
    /// Finds the suggestions for a registration. The comparison ignores case
    /// and hyphens.
    pub fn new(database: &FlarmnetDatabase, registration: &str) -> Self {
        let records: Vec<_> = database.lookup_registration(registration).collect();
        let mut types: Vec<&str> = Vec::new();
        for record in &records {
            if !record.plane_type.is_empty() && !types.contains(&record.plane_type.as_str()) {
                types.push(&record.plane_type);
            }
        }

        let mut preset_ids = Vec::new();
        let mut families: Vec<&Family> = Vec::new();
        let mut unknown_types = Vec::new();
        for type_name in types {
            match match_type_name(type_name) {
                Some(result) => {
                    preset_ids.extend(result.presets.iter().map(|preset| preset.id));
                    families.push(result.family);
                }
                None => unknown_types.push(type_name.to_owned()),
            }
        }
        let variants = families.iter().flat_map(|family| family.presets);
        preset_ids.extend(variants.map(|preset| preset.id));
        let mut seen = HashSet::new();
        preset_ids.retain(|id| seen.insert(*id));

        Self {
            database_available: !database.is_empty(),
            records: records.into_iter().map(Into::into).collect(),
            preset_ids,
            unknown_types,
        }
    }
}

impl From<&FlarmnetRecord> for AircraftSuggestionRecord {
    fn from(record: &FlarmnetRecord) -> Self {
        let text = |text: &str| (!text.is_empty()).then(|| text.to_owned());
        Self {
            radio_id: RadioId::try_from(record.flarm_id.as_str())
                .expect("a FlarmNet ID has six hexadecimal digits"),
            competition_id: text(&record.call_sign),
            type_name: text(&record.plane_type),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok;
    use serde_json::json;

    fn database() -> FlarmnetDatabase {
        let record = |id: &str, registration: &str, type_name: &str, competition_id: &str| {
            json!({
                "flarm_id": id,
                "registration": registration,
                "plane_type": type_name,
                "call_sign": competition_id,
            })
        };
        let json = json!([
            record("DD0007", "D-0007", "LS-7 WL", "4X"),
            record("DD0A01", "D-KXXL", "Duo Discus xT", "XXL"),
            record("3E0A01", "D-KXXL", "LS-7", ""),
            record("DD0022", "D-0022", "Ka-8", ""),
            record("DD0023", "D-0022", "Ka-8", ""),
            record("DD0024", "D-0024", "", ""),
        ]);
        assert_ok!(FlarmnetDatabase::from_json(json.to_string().as_bytes()))
    }

    #[test]
    fn records_give_the_competition_ids_types_and_radio_ids() {
        insta::assert_json_snapshot!(AircraftSuggestions::new(&database(), "d0007"), @r#"
        {
          "databaseAvailable": true,
          "records": [
            {
              "radioId": "DD0007",
              "competitionId": "4X",
              "typeName": "LS-7 WL"
            }
          ],
          "presetIds": [
            "ls-7"
          ],
          "unknownTypes": []
        }
        "#);
    }

    #[test]
    fn matching_variants_of_all_families_come_first() {
        let suggestions = AircraftSuggestions::new(&database(), "D-KXXL");
        let expected = [
            "ls-7",
            "duo-discus-xt",
            "duo-discus",
            "duo-discus-t",
            "duo-discus-x",
            "duo-discus-xl",
            "duo-discus-xlt",
            "duo-discus-fes",
        ];
        assert_eq!(suggestions.preset_ids, expected);
        assert!(suggestions.unknown_types.is_empty());
    }

    #[test]
    fn types_without_a_family_are_unknown() {
        let suggestions = AircraftSuggestions::new(&database(), "D-0022");
        assert_eq!(suggestions.unknown_types, ["Ka-8"]);
        assert!(suggestions.preset_ids.is_empty());

        let suggestions = AircraftSuggestions::new(&database(), "D-0024");
        assert_eq!(suggestions.records.len(), 1);
        assert!(suggestions.unknown_types.is_empty());
    }

    #[test]
    fn missing_database_is_different_from_a_missing_record() {
        let missing = AircraftSuggestions::new(&database(), "D-0099");
        assert!(missing.database_available);
        assert!(missing.records.is_empty());

        let unavailable = AircraftSuggestions::new(&FlarmnetDatabase::default(), "D-0099");
        assert!(!unavailable.database_available);
    }
}
