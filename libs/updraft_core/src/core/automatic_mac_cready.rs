//! The automatic mode of the MacCready value.

use super::Core;
use crate::effect::Effect;
use crate::flight_state::Climb;
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::time::Timestamp;
use crate::{EngineRun, MacCready, MacCreadySource, NavigationTarget, UtcInstant};

/// The shortest climb that counts. Shorter ones are often only a search for the thermal.
const MIN_CLIMB_SECONDS: f64 = 60.;
/// The smallest gain of height in meters of a climb that counts.
const MIN_CLIMB_GAIN: f64 = 100.;
/// The share of a new climb in the climb average. The last three climbs then have about two thirds.
const NEW_CLIMB_SHARE: f64 = 0.3;
/// The highest final glide MC in m/s. The speed to fly of a standard class glider is then almost 200 km/h.
const MAX_FINAL_GLIDE: f64 = 5.;
/// The time constant in seconds that smooths the final glide MC. A pull-up changes it for a short time.
const FINAL_GLIDE_SMOOTHING: f64 = 20.;

/// The smoothed final glide MC.
#[derive(Clone, Copy, Debug)]
pub(super) struct FinalGlideMacCready {
    /// The UTC of the last sample.
    utc: UtcInstant,
    pub meters_per_second: f64,
}

impl Core {
    /// Sets the MacCready value from the flight while the automatic mode is on.
    ///
    /// `sample_utc` is the UTC of the sample that the input recorded, or `None` without a new sample.
    pub(super) fn update_automatic_mac_cready(
        &mut self,
        sample_utc: Option<UtcInstant>,
    ) -> Vec<Effect> {
        if !self.settings.automatic_mac_cready {
            self.final_glide_mac_cready = None;
            return Vec::new();
        }
        let average = self.climb_average();
        let rounded = |meters_per_second| MacCready::calculated(meters_per_second).rounded();
        // Without a final glide, a lower climb average applies at once and not with the smoothing.
        if self.mac_cready_source == MacCreadySource::Climbs
            && rounded(average) < self.glide_performance.mac_cready
            && let Some(final_glide) = &mut self.final_glide_mac_cready
        {
            final_glide.meters_per_second = average;
        }
        if !self.flies_to_the_finish() {
            self.final_glide_mac_cready = None;
        } else if let Some(utc) = sample_utc {
            self.final_glide_mac_cready = self.next_final_glide_mac_cready(utc, average);
        }
        let average = rounded(average);
        let final_glide = self.final_glide_mac_cready;
        let final_glide = final_glide.map(|it| rounded(it.meters_per_second));
        match final_glide.filter(|it| *it > average) {
            Some(mac_cready) => self.set_mac_cready(mac_cready, MacCreadySource::FinalGlide),
            None => self.set_mac_cready(average, MacCreadySource::Climbs),
        }
    }

    /// Sets the final glide MC to its value without the smoothing. Use this after a replay went back, because
    /// the samples before did not have the actions of the pilot in the task.
    pub(super) fn restore_final_glide_mac_cready(&mut self) {
        let solution = self.solve_final_glide(self.climb_average());
        let solution = self.recorder.last_utc().zip(solution);
        self.final_glide_mac_cready =
            solution.map(|(utc, meters_per_second)| FinalGlideMacCready {
                utc,
                meters_per_second,
            });
    }

    fn climb_average(&self) -> f64 {
        let climbs = self.flight_state.as_ref().map(|it| it.climbs());
        climb_average(climbs.unwrap_or_default(), self.counted_engine_runs())
    }

    /// Returns whether the glider flies between the start and the finish of the task, and the task is the
    /// navigation target.
    fn flies_to_the_finish(&self) -> bool {
        let follows_task = self.navigation_target == Some(NavigationTarget::Task);
        follows_task && self.is_in_flight() && self.task.is_between_start_and_finish()
    }

    /// Returns the smoothed final glide MC after a sample at `utc`. It is at least the climb average `average`.
    fn next_final_glide_mac_cready(
        &self,
        utc: UtcInstant,
        average: f64,
    ) -> Option<FinalGlideMacCready> {
        let solution = self.solve_final_glide(average)?;
        let previous = self.final_glide_mac_cready;
        // The value begins at the climb average and rises from there.
        let start = previous.map_or(average, |it| it.meters_per_second.max(average));
        let since = previous.map_or(utc, |it| it.utc);
        let seconds = utc.saturating_since(since).as_secs_f64();
        let weight = -(-seconds / FINAL_GLIDE_SMOOTHING).exp_m1();
        Some(FinalGlideMacCready {
            utc,
            meters_per_second: start + weight * (solution - start),
        })
    }

    /// Returns the MC in m/s at which the arrival height of the task is 0, from `minimum` to
    /// [`MAX_FINAL_GLIDE`]. This is `minimum` when the height is not sufficient for more, or when the arrival
    /// height is not known. `None` without a position or a route ahead.
    fn solve_final_glide(&self, minimum: f64) -> Option<f64> {
        let (position, route) = (self.gps.published()?.position.into(), self.route_ahead()?);
        let mut glide = self.glide_snapshot();
        let mut is_sufficient = |meters_per_second| {
            glide.mac_cready = MacCready::calculated(meters_per_second);
            let arrival = self.task_arrival(&glide, position, &route);
            arrival.is_some_and(|arrival| arrival.margin_meters >= 0.)
        };
        if minimum >= MAX_FINAL_GLIDE || !is_sufficient(minimum) {
            return Some(minimum);
        }
        if is_sufficient(MAX_FINAL_GLIDE) {
            return Some(MAX_FINAL_GLIDE);
        }
        // A higher MC always needs more height. Eight steps give an accuracy of 0.02 m/s.
        let (mut low, mut high) = (minimum, MAX_FINAL_GLIDE);
        for _ in 0..8 {
            let middle = (low + high) / 2.;
            if is_sufficient(middle) {
                low = middle;
            } else {
                high = middle;
            }
        }
        Some(low)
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
