use crate::{InvalidPositiveMass, PositiveMass};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashSet;
use updraft_aircraft_presets as presets;
use updraft_units::{Length, Mass};

/// An item of equipment that the pilot can remove, for example a battery or an oxygen
/// bottle. The empty mass does not include it.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Equipment {
    pub name: String,
    pub mass: PositiveMass,
    /// The distance behind the reference datum, or `null` if it is not known. It is
    /// negative for an item in front of the datum.
    pub arm_meters: Option<f64>,
}

/// Ballast in full pieces that corrects the center of gravity. Each holder in the
/// aircraft has its own trim ballast. The empty mass does not include it.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TrimBallast {
    pub name: String,
    /// The highest permitted mass of all pieces together.
    pub max_mass: PositiveMass,
    pub piece_mass: PositiveMass,
    /// The distance behind the reference datum, or `null` if it is not known. It is
    /// negative for ballast in front of the datum.
    pub arm_meters: Option<f64>,
}

impl TrimBallast {
    /// The mass of one piece if the preset does not have it.
    const DEFAULT_PIECE_KILOGRAMS: f64 = 1.;

    /// Returns the number of full pieces up to the highest permitted mass.
    pub fn max_pieces(&self) -> u32 {
        // Without the tolerance, 3 pieces of 2.2 kg are more than 6.6 kg.
        (self.max_mass.0 / self.piece_mass.0 + 1e-6) as u32
    }
}

impl TryFrom<&presets::Equipment> for Equipment {
    type Error = InvalidPositiveMass;

    fn try_from(equipment: &presets::Equipment) -> Result<Self, InvalidPositiveMass> {
        Ok(Self {
            name: equipment.name.into(),
            mass: equipment.mass.as_kilograms().try_into()?,
            arm_meters: equipment.arm.map(Length::as_meters),
        })
    }
}

impl TryFrom<presets::TrimBallast> for TrimBallast {
    type Error = InvalidPositiveMass;

    fn try_from(ballast: presets::TrimBallast) -> Result<Self, InvalidPositiveMass> {
        let piece_mass = ballast.piece_mass.map(Mass::as_kilograms);
        Ok(Self {
            name: ballast.name.into(),
            max_mass: ballast.max_mass.as_kilograms().try_into()?,
            piece_mass: piece_mass
                .unwrap_or(Self::DEFAULT_PIECE_KILOGRAMS)
                .try_into()?,
            arm_meters: ballast.arm.map(Length::as_meters),
        })
    }
}

/// An item of [`Equipment`] of an aircraft, as the core publishes it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PublishedEquipment {
    pub item: Equipment,
    pub on_board: bool,
}

/// A [`TrimBallast`] of an aircraft, as the core publishes it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PublishedTrimBallast {
    pub ballast: TrimBallast,
    /// The number of pieces on board.
    pub pieces: u32,
    /// The number of full pieces up to the highest permitted mass.
    pub max_pieces: u32,
}

impl PublishedTrimBallast {
    /// Returns the mass of the pieces on board in kilograms.
    pub fn kilograms(&self) -> f64 {
        f64::from(self.pieces) * self.ballast.piece_mass.0
    }
}

/// An item of a [`NamedList`].
pub trait Named {
    fn name(&self) -> &str;

    /// Returns whether `name` identifies this item. Uppercase and lowercase letters make
    /// no difference.
    fn has_name(&self, name: &str) -> bool {
        name_key(self.name()) == name_key(name)
    }
}

impl Named for Equipment {
    fn name(&self) -> &str {
        &self.name
    }
}

impl Named for TrimBallast {
    fn name(&self) -> &str {
        &self.name
    }
}

fn name_key(name: &str) -> String {
    name.trim().to_lowercase()
}

/// A list of items with different names, because the name identifies the item.
///
/// Uppercase and lowercase letters make no difference, and no name is blank.
/// Deserialization fails for other names.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct NamedList<T>(Vec<T>);

impl<T> Default for NamedList<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T: Named> NamedList<T> {
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.0.iter()
    }

    pub fn get(&self, name: &str) -> Option<&T> {
        self.iter().find(|item| item.has_name(name))
    }

    /// Returns the item of this list that became the item at `index` of the `new` list.
    ///
    /// It has the same name. When the pilot changes a name, it has the same index.
    /// Returns `None` for an added item.
    pub fn previous(&self, new: &Self, index: usize) -> Option<&T> {
        self.get(new.0[index].name()).or_else(|| {
            let same_index = self.0.get(index).filter(|_| self.0.len() == new.0.len())?;
            new.get(same_index.name()).is_none().then_some(same_index)
        })
    }
}

impl<T: Named> TryFrom<Vec<T>> for NamedList<T> {
    type Error = InvalidName;

    fn try_from(items: Vec<T>) -> Result<Self, InvalidName> {
        let mut names = HashSet::new();
        for item in &items {
            let name = name_key(item.name());
            if name.is_empty() {
                return Err(InvalidName::Missing);
            }
            if !names.insert(name) {
                return Err(InvalidName::Used);
            }
        }
        Ok(Self(items))
    }
}

impl<'de, T: Named + Deserialize<'de>> Deserialize<'de> for NamedList<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

/// The reason why the items of a [`NamedList`] cannot have their names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum InvalidName {
    #[error("An item has no name")]
    Missing,
    #[error("Two items have the same name")]
    Used,
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};
    use serde_json::json;

    #[test]
    fn names_identify_the_items() {
        let equipment = |names: &[&str]| {
            let items = names.iter();
            let items = items.map(|name| json!({ "name": name, "mass": 2.5, "armMeters": null }));
            serde_json::from_value::<NamedList<Equipment>>(items.collect())
        };
        assert_ok!(equipment(&["Battery A", "Battery B"]));
        insta::assert_snapshot!(assert_err!(equipment(&[" "])), @"An item has no name");
        insta::assert_snapshot!(assert_err!(equipment(&["Fin", "fin "])), @"Two items have the same name");
    }

    #[test]
    fn equipment_and_trim_ballast_of_each_preset_are_valid() {
        let families = updraft_aircraft_presets::FAMILIES.iter();
        for preset in families.flat_map(|family| family.presets) {
            let equipment = [preset.propulsion_equipment, preset.removable_equipment].concat();
            let equipment = equipment.iter().map(Equipment::try_from);
            let equipment = assert_ok!(equipment.collect::<Result<Vec<_>, _>>(), "{}", preset.id);
            assert_ok!(NamedList::try_from(equipment), "{}", preset.id);

            if let Some(ballast) = preset.trim_ballast {
                let ballast = assert_ok!(TrimBallast::try_from(ballast), "{}", preset.id);
                assert_ne!(ballast.max_pieces(), 0, "{}", preset.id);
            }
        }
    }
}
