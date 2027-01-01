//! Inputs that change the aircraft and the pilots.

use super::Core;
use crate::effect::Effect;
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::time::Timestamp;
use crate::topic::Topic;
use crate::{
    AddAircraftError, AddConfigurationError, AircraftProfiles, ChangeAircraftError,
    RemoveAircraftError, RemoveConfigurationError, UnknownAircraft, UnknownPilot,
};

/// Adds an aircraft to the end of the list.
#[derive(Clone, Debug, PartialEq)]
pub struct AddAircraft {
    pub aircraft: crate::Aircraft,
    /// The configuration of the new aircraft that becomes active, or `None` to
    /// keep the active aircraft.
    pub fly: Option<crate::AircraftConfigurationId>,
}

impl Sealed for AddAircraft {}

impl Input for AddAircraft {
    type Response = Result<(), AddAircraftError>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let mut aircraft = core.aircraft.clone();
        match aircraft.add(self.aircraft, self.fly) {
            Ok(()) => replace_aircraft(core, aircraft).with_response(Ok(())),
            Err(error) => Update::empty().with_response(Err(error)),
        }
    }
}

/// Adds a configuration to the end of the list of an aircraft. The active
/// configuration stays the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddAircraftConfiguration {
    pub aircraft_id: crate::AircraftId,
    /// The ID of the new configuration.
    pub configuration_id: crate::AircraftConfigurationId,
    pub name: String,
    pub source: crate::AircraftConfigurationSource,
}

impl Sealed for AddAircraftConfiguration {}

impl Input for AddAircraftConfiguration {
    type Response = Result<(), AddConfigurationError>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let mut aircraft = core.aircraft.clone();
        let Self {
            aircraft_id,
            configuration_id,
            name,
            source,
        } = self;
        match aircraft.add_configuration(aircraft_id, configuration_id, name, source) {
            Ok(()) => replace_aircraft(core, aircraft).with_response(Ok(())),
            Err(error) => Update::empty().with_response(Err(error)),
        }
    }
}

/// Makes a configuration of an aircraft the active one. The bugs stay the same.
/// [`Water::reduced_to_fit()`] limits the water to the new tanks.
///
/// [`Water::reduced_to_fit()`]: crate::Water::reduced_to_fit
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectAircraft {
    pub aircraft_id: crate::AircraftId,
    pub configuration_id: crate::AircraftConfigurationId,
}

impl Sealed for SelectAircraft {}

impl Input for SelectAircraft {
    type Response = Result<(), UnknownAircraft>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let mut aircraft = core.aircraft.clone();
        match aircraft.select(self.aircraft_id, self.configuration_id) {
            Ok(()) if aircraft == core.aircraft => Update::empty().with_response(Ok(())),
            Ok(()) => replace_aircraft(core, aircraft).with_response(Ok(())),
            Err(error) => Update::empty().with_response(Err(error)),
        }
    }
}

/// Changes one value of an aircraft.
#[derive(Clone, Debug, PartialEq)]
pub struct ChangeAircraft {
    pub aircraft_id: crate::AircraftId,
    pub change: crate::AircraftChange,
}

impl Sealed for ChangeAircraft {}

impl Input for ChangeAircraft {
    type Response = Result<(), ChangeAircraftError>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let mut aircraft = core.aircraft.clone();
        match aircraft.change(self.aircraft_id, self.change) {
            Ok(()) if aircraft == core.aircraft => Update::empty().with_response(Ok(())),
            Ok(()) => replace_aircraft(core, aircraft).with_response(Ok(())),
            Err(error) => Update::empty().with_response(Err(error)),
        }
    }
}

/// Changes the second person or the baggage in an aircraft.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChangeLoad {
    pub aircraft_id: crate::AircraftId,
    pub change: crate::LoadChange,
}

impl Sealed for ChangeLoad {}

impl Input for ChangeLoad {
    type Response = Result<(), UnknownAircraft>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let mut aircraft = core.aircraft.clone();
        match aircraft.change_load(self.aircraft_id, self.change, core.pilots.active()) {
            Ok(()) if aircraft == core.aircraft => Update::empty().with_response(Ok(())),
            Ok(()) => replace_aircraft(core, aircraft).with_response(Ok(())),
            Err(error) => Update::empty().with_response(Err(error)),
        }
    }
}

/// Removes an aircraft with all its configurations. The active aircraft cannot
/// be removed, so one aircraft always remains.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemoveAircraft {
    pub aircraft_id: crate::AircraftId,
}

impl Sealed for RemoveAircraft {}

impl Input for RemoveAircraft {
    type Response = Result<(), RemoveAircraftError>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let mut aircraft = core.aircraft.clone();
        match aircraft.remove(self.aircraft_id) {
            Ok(()) => replace_aircraft(core, aircraft).with_response(Ok(())),
            Err(error) => Update::empty().with_response(Err(error)),
        }
    }
}

/// Removes a configuration of an aircraft. The active configuration and the last
/// one of an aircraft cannot be removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemoveAircraftConfiguration {
    pub aircraft_id: crate::AircraftId,
    pub configuration_id: crate::AircraftConfigurationId,
}

impl Sealed for RemoveAircraftConfiguration {}

impl Input for RemoveAircraftConfiguration {
    type Response = Result<(), RemoveConfigurationError>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let mut aircraft = core.aircraft.clone();
        match aircraft.remove_configuration(self.aircraft_id, self.configuration_id) {
            Ok(()) => replace_aircraft(core, aircraft).with_response(Ok(())),
            Err(error) => Update::empty().with_response(Err(error)),
        }
    }
}

/// Changes one value of a pilot.
#[derive(Clone, Debug, PartialEq)]
pub struct ChangePilot {
    pub pilot_id: crate::PilotId,
    pub change: crate::PilotChange,
}

impl Sealed for ChangePilot {}

impl Input for ChangePilot {
    type Response = Result<(), UnknownPilot>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let mut pilots = core.pilots.clone();
        if let Err(error) = pilots.change(self.pilot_id, self.change) {
            return Update::empty().with_response(Err(error));
        }
        if pilots == core.pilots {
            return Update::empty().with_response(Ok(()));
        }
        let mut effects = vec![
            Effect::emit(Topic::Pilots(pilots.clone())),
            Effect::PersistPilots(pilots.clone()),
        ];
        effects.extend(core.change_glide_performance(|core| core.pilots = pilots));
        Update::effects(effects).with_response(Ok(()))
    }
}

/// Returns the aircraft of the pilot with the active configuration.
#[derive(Clone, Copy, Debug)]
pub struct GetAircraft;

impl Sealed for GetAircraft {}

impl Input for GetAircraft {
    type Response = AircraftProfiles;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<AircraftProfiles> {
        Update::empty().with_response(core.aircraft.clone())
    }
}

fn replace_aircraft(core: &mut Core, aircraft: AircraftProfiles) -> Update<()> {
    let runs_before = core.trail_engine_runs();
    let mut effects = vec![
        Effect::emit(Topic::Aircraft(aircraft.published())),
        Effect::PersistAircraft(aircraft.clone()),
    ];
    effects.extend(core.change_glide_performance(|core| {
        if aircraft.active_aircraft_id() != core.aircraft.active_aircraft_id() {
            core.water_dumped_until = None;
        }
        core.aircraft = aircraft;
    }));
    let runs = core.trail_engine_runs();
    if runs != runs_before {
        effects.push(Effect::emit(Topic::TrailEngineRuns(runs)));
    }
    Update::effects(effects)
}
