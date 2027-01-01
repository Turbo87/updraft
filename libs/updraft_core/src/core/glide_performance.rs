//! The values of the day, with the polar and the takeoff mass that follow from them.

use super::Core;
use crate::effect::Effect;
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::time::Timestamp;
use crate::topic::Topic;
use crate::{MacCreadySource, TakeoffMass, UtcInstant, ValuesOfTheDay};

impl Core {
    /// Runs a change of the glide performance, the load, the pilot, or the aircraft, and
    /// returns the changed load and glide performance topics.
    pub(super) fn change_glide_performance(
        &mut self,
        change: impl FnOnce(&mut Self),
    ) -> Vec<Effect> {
        let topic = self.glide_performance_topic();
        let load = self.load_topic();
        change(self);
        self.apply_glide_performance();
        let mut effects = Vec::new();
        let changed = self.load_topic();
        if changed != load {
            effects.push(Effect::emit(changed));
        }
        let changed = self.glide_performance_topic();
        if changed != topic {
            effects.push(Effect::emit(changed));
        }
        effects
    }

    /// Reduces the water to the tanks of the active configuration and the load to the
    /// active aircraft, ends a dump without water to dump, and updates the polar.
    ///
    /// Each change of the aircraft, the pilot, the load, the water, or the bugs needs this
    /// call. The stored polar is otherwise out of date.
    pub(super) fn apply_glide_performance(&mut self) {
        let tanks = self.aircraft.active_water_tanks();
        let water = &mut self.glide_performance.water;
        *water = water.reduced_to_fit(&tanks);
        self.load = self.load.reduced_to_fit(&self.aircraft);
        if water.remaining_dump_seconds(&tanks).unwrap_or_default() == 0. {
            self.water_dumped_until = None;
        }
        let takeoff_mass = self.takeoff_mass().map(|mass| mass.total());
        let performance = &self.glide_performance;
        self.glide_polar = performance.glide_polar(&self.aircraft, takeoff_mass);
        self.sensor_fusion.polar_changed(self.glide_polar.as_ref());
    }

    /// Reduces the water by the running dump up to `at`, and returns the changed load and
    /// glide performance topics.
    ///
    /// The water changes in steps of full seconds, so that the core does not publish
    /// and persist it at each tick.
    pub(super) fn dump_water(&mut self, at: Timestamp) -> Vec<Effect> {
        let Some(dumped_until) = self.water_dumped_until else {
            return Vec::new();
        };
        let seconds = at.saturating_since(dumped_until).as_secs();
        if seconds == 0 {
            return Vec::new();
        }
        self.change_glide_performance(|core| {
            let until = dumped_until.as_millis() + seconds * 1_000;
            core.water_dumped_until = Some(Timestamp::from_millis(until));
            let tanks = core.aircraft.active_water_tanks();
            let water = &mut core.glide_performance.water;
            *water = water.after_dump(seconds as f64, &tanks);
        })
    }

    /// Persists the values of the day after a change, and regularly so that
    /// the stored time stays current.
    pub(super) fn persist_values_of_the_day(&mut self) -> Option<Effect> {
        let values = ValuesOfTheDay {
            last_ran: self.device_utc?.value,
            glide_performance: self.glide_performance.clone(),
            qnh: self.qnh,
            load: self.load,
        };
        if let Some(persisted) = &self.persisted_values_of_the_day
            && !values.must_replace(persisted)
        {
            return None;
        }
        self.persisted_values_of_the_day = Some(values.clone());
        Some(Effect::PersistValuesOfTheDay(values))
    }

    pub(super) fn glide_performance_topic(&self) -> Topic {
        let performance = &self.glide_performance;
        let dump_running = self.water_dumped_until.is_some();
        Topic::GlidePerformance(performance.published(
            &self.aircraft,
            self.takeoff_mass().map(|mass| mass.total()),
            dump_running,
            self.mac_cready_source,
        ))
    }

    pub(super) fn load_topic(&self) -> Topic {
        Topic::Load(self.load.published(self.takeoff_mass()))
    }

    pub(super) fn takeoff_mass(&self) -> Option<TakeoffMass> {
        TakeoffMass::new(
            &self.aircraft,
            self.pilots.active(),
            &self.load,
            &self.glide_performance.water,
        )
    }
}

/// Sets the MacCready value and turns the [automatic mode](crate::UseAutomaticMacCready) off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SetMacCready {
    pub mac_cready: crate::MacCready,
}

impl Sealed for SetMacCready {}

impl Input for SetMacCready {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        let mut effects = core.set_automatic_mac_cready(false);
        effects.extend(core.set_mac_cready(self.mac_cready, MacCreadySource::Manual));
        Update::effects(effects)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SetBugs {
    pub bugs: crate::Bugs,
}

impl Sealed for SetBugs {}

impl Input for SetBugs {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        Update::effects(core.change_glide_performance(|core| {
            core.glide_performance.bugs = self.bugs;
        }))
    }
}

/// Changes the second person or the baggage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChangeLoad {
    pub change: crate::LoadChange,
}

impl Sealed for ChangeLoad {}

impl Input for ChangeLoad {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        Update::effects(core.change_glide_performance(|core| {
            core.load = core.load.with(self.change, core.pilots.active());
        }))
    }
}

/// Changes the water in all tanks together, see [`Water::with_total()`].
///
/// [`Water::with_total()`]: crate::Water::with_total
#[derive(Clone, Debug, PartialEq)]
pub struct SetWater {
    pub total: crate::WaterAmount,
    /// The water that gives the ratio between the tanks. During a drag, this is the
    /// water at the start of the drag. A drag to empty or full tanks and back then
    /// keeps the ratio.
    pub start: crate::Water,
}

impl Sealed for SetWater {}

impl Input for SetWater {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        let tanks = core.aircraft.active_water_tanks();
        Update::effects(core.change_glide_performance(|core| {
            core.glide_performance.water = self.start.with_total(self.total, &tanks);
        }))
    }
}

/// Changes the water in one tank, up to its capacity.
///
/// Nothing changes if the active configuration has no tank with this name.
#[derive(Clone, Debug, PartialEq)]
pub struct SetTankWater {
    pub tank: String,
    pub amount: crate::WaterAmount,
}

impl Sealed for SetTankWater {}

impl Input for SetTankWater {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        Update::effects(core.change_glide_performance(|core| {
            core.glide_performance.water.set(&self.tank, self.amount);
        }))
    }
}

/// Starts or stops the estimated dump of the water in flight.
///
/// A dump reduces the water in each tank of the active configuration that has a dump
/// time. It ends when the last of these tanks is empty, and when another aircraft
/// becomes active. It does not start if all these tanks are empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetWaterDump {
    pub running: bool,
}

impl Sealed for SetWaterDump {}

impl Input for SetWaterDump {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<()> {
        Update::effects(core.change_glide_performance(|core| {
            core.water_dumped_until = match self.running {
                true => core.water_dumped_until.or(Some(at)),
                false => None,
            };
        }))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SetQnh {
    pub qnh: crate::Qnh,
}

impl Sealed for SetQnh {}

impl Input for SetQnh {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        if core.qnh == self.qnh {
            return Update::empty();
        }
        core.qnh = self.qnh;
        Update::effects(vec![Effect::emit(Topic::Qnh(self.qnh))])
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

impl Sealed for RestoreValuesOfTheDay {}

impl Input for RestoreValuesOfTheDay {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        if self.values.survive_a_start_at(self.utc) {
            core.glide_performance = self.values.glide_performance;
            core.qnh = self.values.qnh;
            core.load = self.values.load;
            core.apply_glide_performance();
        }
        Update::empty()
    }
}
