//! The automatic mode of the MacCready value.

use super::Core;
use crate::effect::Effect;
use crate::flight_state::Climb;
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::time::Timestamp;
use crate::{EngineRun, MacCready, MacCreadySource};

/// The shortest climb that counts. Shorter ones are often only a search for the thermal.
const MIN_CLIMB_SECONDS: f64 = 60.;
/// The smallest gain of height in meters of a climb that counts.
const MIN_CLIMB_GAIN: f64 = 100.;
/// The share of a new climb in the climb average. The last three climbs then have about two thirds.
const NEW_CLIMB_SHARE: f64 = 0.3;

impl Core {
    /// Sets the MacCready value from the flight while the automatic mode is on.
    pub(super) fn update_automatic_mac_cready(&mut self) -> Vec<Effect> {
        if !self.settings.automatic_mac_cready {
            return Vec::new();
        }
        let climbs = self.flight_state.as_ref().map(|it| it.climbs());
        let average = climb_average(climbs.unwrap_or_default(), self.counted_engine_runs());
        self.set_mac_cready(MacCready::rounded(average), MacCreadySource::Climbs)
    }

    pub(super) fn set_mac_cready(
        &mut self,
        mac_cready: MacCready,
        source: MacCreadySource,
    ) -> Vec<Effect> {
        if (self.glide_performance.mac_cready, self.mac_cready_source) == (mac_cready, source) {
            return Vec::new();
        }
        self.change_glide_performance(|core| {
            core.glide_performance.mac_cready = mac_cready;
            core.mac_cready_source = source;
        })
    }

    /// Turns the automatic mode on or off and stores this choice.
    pub(super) fn set_automatic_mac_cready(&mut self, enabled: bool) -> Vec<Effect> {
        if self.settings.automatic_mac_cready == enabled {
            return Vec::new();
        }
        self.settings.automatic_mac_cready = enabled;
        vec![
            Effect::emit(self.settings.as_topic()),
            Effect::persist_settings(self.settings_snapshot()),
        ]
    }
}

/// Returns the average rate of the climbs in m/s. Each climb has less weight than the one after it.
///
/// Climbs with a running engine do not count. Without a climb that counts, this is the default of
/// [`MacCready`].
fn climb_average(climbs: &[Climb], engine_runs: impl Iterator<Item = EngineRun> + Clone) -> f64 {
    let counts = |climb: &&Climb| {
        let mut runs = engine_runs.clone();
        let has_engine = runs.any(|run| {
            let stops_before = run.stop.is_some_and(|stop| stop.utc <= climb.start);
            run.start.utc < climb.end && !stops_before
        });
        climb.seconds() >= MIN_CLIMB_SECONDS && climb.gain() >= MIN_CLIMB_GAIN && !has_engine
    };
    let rates = climbs.iter().filter(counts);
    let rates = rates.map(|climb| climb.gain() / climb.seconds());
    let start = MacCready::default().meters_per_second();
    rates.fold(start, |average, rate| {
        average + NEW_CLIMB_SHARE * (rate - average)
    })
}

/// Turns the automatic mode of the MacCready value on. [`SetMacCready`](crate::SetMacCready) turns it off.
#[derive(Clone, Copy, Debug)]
pub struct UseAutomaticMacCready;

impl Sealed for UseAutomaticMacCready {}

impl Input for UseAutomaticMacCready {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        // The core calculates the value after each input.
        Update::effects(core.set_automatic_mac_cready(true))
    }
}
