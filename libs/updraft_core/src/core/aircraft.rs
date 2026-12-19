//! Inputs that change the aircraft and the pilots.

use super::Core;
use crate::effect::Effect;
use crate::input::{Input, Update};
use crate::time::Timestamp;
use crate::topic::Topic;
use crate::{
    AddAircraft, AddAircraftConfiguration, AddAircraftError, AddConfigurationError,
    AircraftProfiles, ChangeAircraft, ChangeAircraftError, ChangePilot, RemoveAircraft,
    RemoveAircraftConfiguration, RemoveAircraftError, RemoveConfigurationError, SelectAircraft,
    UnknownAircraft, UnknownPilot,
};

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

impl Input for crate::GetAircraft {
    type Response = AircraftProfiles;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<AircraftProfiles> {
        Update::empty().with_response(core.aircraft.clone())
    }
}

fn replace_aircraft(core: &mut Core, aircraft: AircraftProfiles) -> Update<()> {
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
    Update::effects(effects)
}
