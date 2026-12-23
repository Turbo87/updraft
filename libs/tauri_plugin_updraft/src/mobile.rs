use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tauri::{
    AppHandle, Runtime,
    ipc::Channel,
    plugin::{PluginApi, PluginHandle},
};
use uuid::Uuid;

pub fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    api: PluginApi<R, C>,
) -> crate::Result<UpdraftMobile<R>> {
    let handle = api.register_android_plugin("aero.updraft.mobile", "UpdraftMobilePlugin")?;
    Ok(UpdraftMobile(handle))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StartAudioArgs<'a> {
    path: &'a std::path::Path,
    segment: &'a str,
    application: &'a str,
    previous_bytes: u64,
    events: &'a Channel,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StartSessionArgs {
    fixes: Channel,
    quit_requests: Channel,
}

#[derive(Serialize)]
struct StartBarometerArgs<'a> {
    samples: &'a Channel,
}

#[derive(Serialize)]
struct StartNetworkReportsArgs {
    reports: Channel,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StartSppAttemptArgs<'a> {
    address: &'a str,
    service_uuid: Uuid,
    events: Channel,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CancelSppAttemptArgs {
    connection_id: crate::SppConnectionId,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ShareFilesArgs<'a> {
    paths: &'a [std::path::PathBuf],
    mime_type: &'a str,
    label: &'a str,
}

#[derive(Serialize)]
struct DocumentDisplayNameArgs<'a> {
    uri: &'a str,
}

#[derive(Deserialize)]
struct DocumentDisplayName {
    name: Option<String>,
}

/// Access to the session controls the Kotlin plugin implements.
pub struct UpdraftMobile<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> UpdraftMobile<R> {
    /// Reads the display name of a selected Android document URI.
    pub fn document_display_name(&self, uri: &str) -> crate::Result<Option<String>> {
        let result: DocumentDisplayName = self
            .0
            .run_mobile_plugin("documentDisplayName", DocumentDisplayNameArgs { uri })?;
        Ok(result.name)
    }

    /// Returns the names of the phone and of its GNSS receiver.
    ///
    /// This shows no prompt, so it can block the app start for a moment.
    ///
    /// # Errors
    ///
    /// Fails if the plugin cannot answer.
    pub fn phone_info(&self) -> crate::Result<crate::PhoneInfo> {
        self.0
            .run_mobile_plugin("phoneInfo", ())
            .map_err(Into::into)
    }

    /// Opens the share sheet for one or more files.
    ///
    /// `mime_type` applies only to a single file. Android can show `label` to the pilot. The folder of
    /// the files must be in `file_paths.xml`.
    ///
    /// # Errors
    ///
    /// Fails if Android cannot grant read access or open the share sheet.
    pub fn share_files(
        &self,
        paths: &[std::path::PathBuf],
        mime_type: &str,
        label: &str,
    ) -> crate::Result<()> {
        let args = ShareFilesArgs {
            paths,
            mime_type,
            label,
        };
        self.0
            .run_mobile_plugin("shareFiles", args)
            .map_err(Into::into)
    }

    /// Requests microphone access after the pilot enables audio.
    ///
    /// # Errors
    ///
    /// Fails if Android denies the request or the plugin cannot run it.
    pub fn request_microphone(&self) -> crate::Result<()> {
        self.0
            .run_mobile_plugin("requestMicrophone", ())
            .map_err(Into::into)
    }

    /// Starts a segment next to the open debug file at `path`.
    ///
    /// Returns an immediate refusal or sends progress and the final event on `events`.
    /// `previous_bytes` excludes the open debug file, which Android measures while recording.
    ///
    /// # Errors
    ///
    /// Fails if the foreground service cannot start.
    pub fn start_audio(
        &self,
        path: &std::path::Path,
        segment: &str,
        application: &str,
        previous_bytes: u64,
        events: &Channel,
    ) -> crate::Result<Option<crate::AudioEvent>> {
        let args = StartAudioArgs {
            path,
            segment,
            application,
            previous_bytes,
            events,
        };
        self.0
            .run_mobile_plugin("startAudio", args)
            .map_err(Into::into)
    }

    /// Waits for the encoder to close and returns its final event, if any.
    ///
    /// # Errors
    ///
    /// Fails if the service does not stop in time or the plugin cannot reach it.
    pub fn stop_audio(&self) -> crate::Result<Option<crate::AudioEvent>> {
        self.0
            .run_mobile_plugin("stopAudio", ())
            .map_err(Into::into)
    }

    /// Returns the current Android bonded-device state.
    pub fn bonded_bluetooth_devices(&self) -> crate::Result<crate::BondedBluetoothDevices> {
        self.0
            .run_mobile_plugin("bondedBluetoothDevices", ())
            .map_err(Into::into)
    }

    /// Starts a session, which reports every [`crate::Fix`] its receiver
    /// produces on `fixes` until the session is stopped.
    ///
    /// The Quit action of the session notification sends a message on
    /// `quit_requests`. The platform then expects the caller to run its quit
    /// sequence and to call [`Self::quit()`].
    ///
    /// The session also runs if the internal GPS does not.
    ///
    /// # Errors
    ///
    /// Fails if Android refuses the foreground service.
    pub fn start_session(
        &self,
        fixes: Channel,
        quit_requests: Channel,
    ) -> crate::Result<crate::InternalGpsStatus> {
        self.0
            .run_mobile_plugin(
                "startSession",
                StartSessionArgs {
                    fixes,
                    quit_requests,
                },
            )
            .map_err(Into::into)
    }

    /// Repeats [`Self::start_session()`] with its channels when the pilot returns to the app.
    ///
    /// This starts the internal GPS if the pilot allowed location in the meantime. It shows
    /// no permission prompts. Returns `None` if there was nothing to start, for example while
    /// the pilot still answers the prompts of the first start.
    ///
    /// # Errors
    ///
    /// Fails if Android refuses the foreground service. A running session then continues.
    pub fn resume_session(&self) -> crate::Result<Option<crate::InternalGpsStatus>> {
        self.0
            .run_mobile_plugin("resumeSession", ())
            .map_err(Into::into)
    }

    /// Returns the state of the internal GPS.
    ///
    /// Returns `None` until a session start with location access ends.
    ///
    /// # Errors
    ///
    /// Fails if the plugin cannot answer.
    pub fn internal_gps_status(&self) -> crate::Result<Option<crate::InternalGpsStatus>> {
        self.0
            .run_mobile_plugin("internalGpsStatus", ())
            .map_err(Into::into)
    }

    pub fn stop_session(&self) -> crate::Result<()> {
        self.0
            .run_mobile_plugin("stopSession", ())
            .map_err(Into::into)
    }

    /// Stops the session and ends the process.
    ///
    /// The platform ends the process while the call is in flight, so an `Ok`
    /// says only that the platform accepted the quit.
    pub fn quit(&self) -> crate::Result<()> {
        self.0.run_mobile_plugin("quit", ()).map_err(Into::into)
    }

    /// Reports the current [`crate::DefaultNetwork`] and each change on `reports` for the
    /// life of the process.
    ///
    /// The first report can be [`crate::DefaultNetwork::Absent`] although a network exists.
    /// The report of this network then follows immediately.
    ///
    /// # Errors
    ///
    /// Fails if Android refuses the network callback. The [`crate::DefaultNetwork::Absent`]
    /// report that `reports` can already have is then not valid.
    pub fn start_network_reports(&self, reports: Channel) -> crate::Result<()> {
        self.0
            .run_mobile_plugin("startNetworkReports", StartNetworkReportsArgs { reports })
            .map_err(Into::into)
    }

    /// Sends the samples of the internal barometer on `samples` until
    /// [`Self::stop_barometer()`].
    ///
    /// Each message is one batch of samples as JSON. A call while the
    /// barometer runs replaces the earlier channel.
    ///
    /// # Errors
    ///
    /// Fails if the device has no barometer or Android refuses the listener.
    pub fn start_barometer(&self, samples: &Channel) -> crate::Result<()> {
        self.0
            .run_mobile_plugin("startBarometer", StartBarometerArgs { samples })
            .map_err(Into::into)
    }

    /// Stops the barometer. The batch that is not sent yet is lost.
    ///
    /// # Errors
    ///
    /// Fails if the plugin cannot run the call.
    pub fn stop_barometer(&self) -> crate::Result<()> {
        self.0
            .run_mobile_plugin("stopBarometer", ())
            .map_err(Into::into)
    }

    pub fn start_spp_attempt(
        &self,
        address: &str,
        service_uuid: Uuid,
        events: Channel,
    ) -> crate::Result<()> {
        let args = StartSppAttemptArgs {
            address,
            service_uuid,
            events,
        };

        self.0
            .run_mobile_plugin("startSppAttempt", args)
            .map_err(Into::into)
    }

    pub fn cancel_spp_attempt(&self, connection_id: crate::SppConnectionId) -> crate::Result<()> {
        self.0
            .run_mobile_plugin("cancelSppAttempt", CancelSppAttemptArgs { connection_id })
            .map_err(Into::into)
    }
}
