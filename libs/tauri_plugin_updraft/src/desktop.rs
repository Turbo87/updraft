use serde::de::DeserializeOwned;
use tauri::{AppHandle, Runtime, ipc::Channel, plugin::PluginApi};
use uuid::Uuid;

pub fn init<R: Runtime, C: DeserializeOwned>(
    app: &AppHandle<R>,
    _api: PluginApi<R, C>,
) -> crate::Result<UpdraftMobile<R>> {
    Ok(UpdraftMobile(app.clone()))
}

/// A no-op implementation so the crate builds on desktop.
pub struct UpdraftMobile<R: Runtime>(AppHandle<R>);

impl<R: Runtime> UpdraftMobile<R> {
    /// Reports that desktop cannot configure Android Bluetooth SPP devices.
    pub fn bonded_bluetooth_devices(&self) -> crate::Result<crate::BondedBluetoothDevices> {
        Ok(crate::BondedBluetoothDevices::Unsupported)
    }

    /// Reports that the desktop app has no internal GPS.
    pub fn start_session(
        &self,
        _fixes: Channel,
        _quit_requests: Channel,
        _microphone: bool,
    ) -> crate::Result<crate::InternalGpsStatus> {
        Ok(crate::InternalGpsStatus::Unavailable {
            reason: "the desktop app does not use an internal GPS".to_owned(),
        })
    }

    /// Returns `None`, because the desktop app has no internal GPS.
    pub fn internal_gps_status(&self) -> crate::Result<Option<crate::InternalGpsStatus>> {
        Ok(None)
    }

    /// Returns `None`, because the desktop app does not use a microphone.
    pub fn microphone_access(&self) -> crate::Result<Option<bool>> {
        Ok(None)
    }

    pub fn request_microphone(&self) -> crate::Result<()> {
        Ok(())
    }

    pub fn stop_session(&self) -> crate::Result<()> {
        Ok(())
    }

    /// Ends the desktop app.
    pub fn quit(&self) -> crate::Result<()> {
        self.0.exit(0);
        Ok(())
    }

    pub fn start_spp_attempt(
        &self,
        _address: &str,
        _service_uuid: Uuid,
        _events: Channel,
    ) -> crate::Result<()> {
        Ok(())
    }

    pub fn cancel_spp_attempt(&self, _connection_id: crate::SppConnectionId) -> crate::Result<()> {
        Ok(())
    }
}
