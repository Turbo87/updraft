use crate::{FAMILIES, Family, Preset};

/// The family and the presets that match the name of an aircraft type.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeNameMatch {
    /// The family that the type belongs to.
    pub family: &'static Family,
    /// The variants with this name, in the order of the family. The list is
    /// empty when the name identifies only the family.
    pub presets: Vec<&'static Preset>,
}

/// Finds the family and the presets for a free-text type name, for example from
/// FlarmNet.
///
/// A variant matches when its name or one of its alternative names is equal to
/// the type name. Several variants can have the same alternative name.
/// Otherwise, the family matches whose name the type name contains at the start
/// of a word. "LS-8 neo" therefore finds the family LS 8, but "Zwergreiher" does
/// not find the family Reiher. The longest family name has priority, so "Duo
/// Discus WL" does not find the family Discus.
///
/// The comparison uses only ASCII letters and digits and ignores case. Returns
/// `None` when no family matches.
pub fn match_type_name(type_name: &str) -> Option<TypeNameMatch> {
    let key = comparison_key(type_name);
    let exact = FAMILIES.iter().find_map(|family| {
        let presets: Vec<_> = family
            .presets
            .iter()
            .filter(|preset| names(preset).any(|name| comparison_key(name) == key))
            .collect();
        (!presets.is_empty()).then_some(TypeNameMatch { family, presets })
    });
    exact.or_else(|| {
        let family = FAMILIES
            .iter()
            .filter(|family| contains_words(type_name, family.name))
            .max_by_key(|family| comparison_key(family.name).len())?;
        let presets = Vec::new();
        Some(TypeNameMatch { family, presets })
    })
}

/// Returns whether `type_name` contains `name` at the start of a word.
///
/// A capital letter after a small letter also starts a word, for example the "A"
/// in `StdAstir`.
fn contains_words(type_name: &str, name: &str) -> bool {
    let name = comparison_key(name);
    let mut previous = ' ';
    type_name.char_indices().any(|(index, character)| {
        let starts_word = !previous.is_ascii_alphabetic()
            || previous.is_ascii_lowercase() && character.is_ascii_uppercase();
        previous = character;
        starts_word && comparison_key(&type_name[index..]).starts_with(&name)
    })
}

fn names(preset: &Preset) -> impl Iterator<Item = &'static str> {
    std::iter::once(preset.name).chain(preset.alternative_names.iter().copied())
}

fn comparison_key(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|character| character.to_ascii_lowercase())
        .collect()
}
