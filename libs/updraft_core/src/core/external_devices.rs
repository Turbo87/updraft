//! Inputs that change the external devices.

use super::Core;
use crate::connection::{ConnectionSpec, ExternalDeviceId};
use crate::effect::Effect;
use crate::external_device::{InvalidExternalDeviceOrder, UnknownExternalDevice};
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::ownship::SourceId;
use crate::time::Timestamp;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddExternalDevice {
    pub spec: ConnectionSpec,
}

impl AddExternalDevice {
    pub fn new(spec: ConnectionSpec) -> Self {
        Self { spec }
    }
}

impl Sealed for AddExternalDevice {}

impl Input for AddExternalDevice {
    type Response = ExternalDeviceId;

    fn apply_to(self, core: &mut Core, _at: Timestamp) -> Update<Self::Response> {
        let device_id = core.external_devices.add(self.spec.clone());
        let mut effects = vec![Effect::open(device_id, self.spec)];
        effects.push(Effect::emit(core.external_devices.as_topic()));
        effects.push(Effect::persist_settings(core.settings_snapshot()));
        Update::effects(effects).with_response(device_id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeleteExternalDevice {
    pub device_id: ExternalDeviceId,
}

impl DeleteExternalDevice {
    pub fn new(device_id: ExternalDeviceId) -> Self {
        Self { device_id }
    }
}

impl Sealed for DeleteExternalDevice {}

impl Input for DeleteExternalDevice {
    type Response = Result<(), UnknownExternalDevice>;

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let before = core.instruments();
        let Some(device) = core.external_devices.remove(self.device_id) else {
            return Update::empty().with_response(Err(UnknownExternalDevice {
                device_id: self.device_id,
            }));
        };
        let mut effects = Vec::new();
        if device.config.enabled {
            effects.push(Effect::close(self.device_id));
        }
        core.reselect_after_source_reset(SourceId::External(self.device_id), at);
        let after = core.instruments();
        if after != before {
            effects.push(Effect::emit(after.as_topic()));
        }
        effects.push(Effect::emit(core.external_devices.as_topic()));
        effects.push(Effect::persist_settings(core.settings_snapshot()));
        Update::effects(effects).with_response(Ok(()))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReorderExternalDevices {
    pub order: Vec<ExternalDeviceId>,
}

impl ReorderExternalDevices {
    pub fn new(order: impl Into<Vec<ExternalDeviceId>>) -> Self {
        Self {
            order: order.into(),
        }
    }
}

impl Sealed for ReorderExternalDevices {}

impl Input for ReorderExternalDevices {
    type Response = Result<(), InvalidExternalDeviceOrder>;

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let before = core.instruments();
        match core.external_devices.reorder(&self.order) {
            Ok(false) => return Update::empty().with_response(Ok(())),
            Ok(true) => {}
            Err(error) => return Update::empty().with_response(Err(error)),
        }
        core.reevaluate_flight_data(at);

        let mut effects = Vec::new();
        let after = core.instruments();
        if after != before {
            effects.push(Effect::emit(after.as_topic()));
        }
        effects.push(Effect::emit(core.external_devices.as_topic()));
        effects.push(Effect::persist_settings(core.settings_snapshot()));
        Update::effects(effects).with_response(Ok(()))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditExternalDevice {
    pub device_id: ExternalDeviceId,
    pub spec: ConnectionSpec,
}

impl EditExternalDevice {
    pub fn new(device_id: ExternalDeviceId, spec: ConnectionSpec) -> Self {
        Self { device_id, spec }
    }
}

impl Sealed for EditExternalDevice {}

impl Input for EditExternalDevice {
    type Response = Result<(), UnknownExternalDevice>;

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let before = core.instruments();
        let Some(device) = core.external_devices.get_mut(self.device_id) else {
            return Update::empty().with_response(Err(UnknownExternalDevice {
                device_id: self.device_id,
            }));
        };
        if device.config.spec == self.spec {
            return Update::empty().with_response(Ok(()));
        }
        let enabled = device.config.enabled;
        device.config.spec = self.spec.clone();
        device.reset_runtime();
        core.traffic.reset_position_epochs(Some(self.device_id));

        let mut effects = Vec::new();
        if enabled {
            effects.push(Effect::close(self.device_id));
            effects.push(Effect::open(self.device_id, self.spec));
        }
        core.reselect_after_source_reset(SourceId::External(self.device_id), at);
        let after = core.instruments();
        if after != before {
            effects.push(Effect::emit(after.as_topic()));
        }
        effects.push(Effect::emit(core.external_devices.as_topic()));
        effects.push(Effect::persist_settings(core.settings_snapshot()));
        Update::effects(effects).with_response(Ok(()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetExternalDeviceEnabled {
    pub device_id: ExternalDeviceId,
    pub enabled: bool,
}

impl SetExternalDeviceEnabled {
    pub fn enabled(device_id: ExternalDeviceId) -> Self {
        Self {
            device_id,
            enabled: true,
        }
    }

    pub fn disabled(device_id: ExternalDeviceId) -> Self {
        Self {
            device_id,
            enabled: false,
        }
    }
}

impl Sealed for SetExternalDeviceEnabled {}

impl Input for SetExternalDeviceEnabled {
    type Response = Result<(), UnknownExternalDevice>;

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let before = core.instruments();
        let Some(device) = core.external_devices.get_mut(self.device_id) else {
            return Update::empty().with_response(Err(UnknownExternalDevice {
                device_id: self.device_id,
            }));
        };
        if device.config.enabled == self.enabled {
            return Update::empty().with_response(Ok(()));
        }
        device.config.enabled = self.enabled;
        device.reset_runtime();
        core.traffic.reset_position_epochs(Some(self.device_id));
        let spec = device.config.spec.clone();

        let mut effects = if self.enabled {
            vec![Effect::open(self.device_id, spec)]
        } else {
            vec![Effect::close(self.device_id)]
        };
        core.reselect_after_source_reset(SourceId::External(self.device_id), at);
        let after = core.instruments();
        if after != before {
            effects.push(Effect::emit(after.as_topic()));
        }
        effects.push(Effect::emit(core.external_devices.as_topic()));
        effects.push(Effect::persist_settings(core.settings_snapshot()));
        Update::effects(effects).with_response(Ok(()))
    }
}
