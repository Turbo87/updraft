mod reconnect;
#[cfg(any(target_os = "android", test))]
mod spp;
pub mod tcp;

use crate::debug_recording::DebugRecorder;
use crate::driver::{DriverHandle, StopFn};
use tauri::{AppHandle, Runtime};
#[cfg(not(target_os = "android"))]
use updraft_core::{ConnectionChanged, ConnectionState};
use updraft_core::{ConnectionSpec, ExternalDeviceId};

/// Brings up the transport for one connection spec.
///
/// The core names a link and how to reach it. Which socket type that
/// implies, and everything about keeping it alive, stops here. `position` is
/// the index of the device in the device list, for the debug recording.
pub fn open<R: Runtime>(
    device_id: ExternalDeviceId,
    spec: ConnectionSpec,
    position: usize,
    handle: DriverHandle,
    app: AppHandle<R>,
    recorder: &DebugRecorder,
) -> StopFn {
    match spec {
        ConnectionSpec::Tcp { ref host, port } => {
            let recording = recorder.external_device(&spec, position);
            tcp::run(device_id, host.clone(), port, handle, recording)
        }
        ConnectionSpec::BluetoothSpp {
            ref address,
            service_uuid,
        } => {
            #[cfg(target_os = "android")]
            {
                let recording = recorder.external_device(&spec, position);
                spp::run(
                    device_id,
                    address.clone(),
                    service_uuid,
                    handle,
                    recording,
                    app,
                )
            }
            #[cfg(not(target_os = "android"))]
            {
                let _ = (app, service_uuid);
                tracing::warn!(?device_id, %address, "Bluetooth SPP transport is unsupported");
                tauri::async_runtime::spawn(async move {
                    let input = ConnectionChanged::new(device_id, ConnectionState::Disconnected);
                    let _ = handle.send(input).await;
                });
                Box::new(|| {})
            }
        }
    }
}
