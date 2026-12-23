//! The satellites that a fix of the internal GNSS used.

use std::ops::RangeInclusive;

/// The GPS numbers and the GLONASS slots that an `F` record can contain.
const NUMBERS: RangeInclusive<i32> = 1..=32;
/// The difference between a GLONASS slot and its ID in an `F` record.
const GLONASS_OFFSET: i32 = 64;

/// A satellite that the GNSS receiver of the phone used for a fix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Satellite {
    /// A GPS satellite with its number, which starts at 1.
    Gps(i32),
    /// A GLONASS satellite with its orbital slot, which starts at 1. Android sends a number from 93 to
    /// 106 when it does not know the slot.
    Glonass(i32),
    /// A satellite of another system. An `F` record cannot contain it, because its number can be the
    /// same as the one of a GPS satellite.
    Other,
}

impl Satellite {
    /// Returns the ID for an `F` record, from 1 to 32 for GPS and from 65 to 96 for GLONASS.
    fn id(self) -> Option<i32> {
        let (number, offset) = match self {
            Self::Gps(number) => (number, 0),
            Self::Glonass(slot) => (slot, GLONASS_OFFSET),
            Self::Other => return None,
        };
        NUMBERS.contains(&number).then_some(number + offset)
    }
}

/// The satellites that the GNSS receiver of the phone used for a fix.
///
/// Create it from an iterator that has each satellite once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UsedSatellites {
    /// The number of satellites of all systems.
    pub(super) count: u8,
    pub(super) ids: SatelliteIds,
}

impl FromIterator<Satellite> for UsedSatellites {
    fn from_iter<T: IntoIterator<Item = Satellite>>(satellites: T) -> Self {
        let mut used = Self::default();
        for satellite in satellites {
            used.count = used.count.saturating_add(1);
            let SatelliteIds(ids) = &mut used.ids;
            *ids |= satellite.id().map_or(0, |id| 1 << id);
        }
        used
    }
}

/// The IDs for an `F` record, with one bit for each ID.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SatelliteIds(u128);

impl SatelliteIds {
    pub fn is_empty(self) -> bool {
        self == Self::default()
    }

    /// Returns the IDs in ascending order.
    pub fn iter(self) -> impl Iterator<Item = u32> {
        let Self(ids) = self;
        (0..u128::BITS).filter(move |id| ids >> id & 1 == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::Satellite::{Glonass, Gps, Other};
    use super::*;

    #[test]
    fn only_gps_numbers_and_glonass_slots_have_an_id() {
        let glonass = [106, 93, 33, 32, 1, 0].map(Glonass);
        let gps = [i32::MAX, 33, 32, 1, 0, -1].map(Gps);
        let satellites = [Other].into_iter().chain(glonass).chain(gps);
        let used: UsedSatellites = satellites.collect();

        assert_eq!(used.count, 13);
        assert_eq!(used.ids.iter().collect::<Vec<_>>(), [1, 32, 65, 96]);
    }
}
