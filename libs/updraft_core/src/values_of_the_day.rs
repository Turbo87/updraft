use crate::{GlidePerformance, Load, Qnh, UtcInstant};
use serde::{Deserialize, Serialize};

/// The time without a running Updraft after which the values reset.
const MAX_GAP_MILLISECONDS: i64 = 3 * 60 * 60 * 1000;

/// The longest time that [`ValuesOfTheDay::last_ran`] can be behind.
const PERSIST_INTERVAL_MILLISECONDS: u64 = 60 * 1000;

/// The values that the pilot sets for one flight, as the shell stores them.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValuesOfTheDay {
    /// The shell UTC at which Updraft last ran.
    pub last_ran: UtcInstant,
    pub glide_performance: GlidePerformance,
    pub qnh: Qnh,
    #[serde(default)]
    pub load: Load,
}

impl ValuesOfTheDay {
    /// Returns `true` if a start at `utc` keeps the values.
    ///
    /// A system clock that moved back also keeps them.
    pub(crate) fn survive_a_start_at(&self, utc: UtcInstant) -> bool {
        let gap = utc
            .unix_milliseconds()
            .saturating_sub(self.last_ran.unix_milliseconds());
        gap < MAX_GAP_MILLISECONDS
    }

    /// Returns `true` if `self` must replace the `persisted` values.
    ///
    /// Android can kill the process without notice. The time therefore needs
    /// regular writes, also without a changed value.
    pub(crate) fn must_replace(&self, persisted: &Self) -> bool {
        let last_ran = persisted.last_ran;
        let age = self
            .last_ran
            .unix_milliseconds()
            .abs_diff(last_ran.unix_milliseconds());
        age >= PERSIST_INTERVAL_MILLISECONDS
            || self.glide_performance != persisted.glide_performance
            || self.qnh != persisted.qnh
            || self.load != persisted.load
    }
}

/// Restores the values that the shell read at startup.
///
/// The values reset instead when Updraft last ran 3 or more hours before
/// `utc`. The shell applies this before the first [`UtcTick`], because the
/// core persists its current values at that input.
///
/// [`UtcTick`]: crate::UtcTick
#[derive(Clone, Debug)]
pub struct RestoreValuesOfTheDay {
    pub values: ValuesOfTheDay,
    /// The shell UTC at startup.
    pub utc: UtcInstant,
}
