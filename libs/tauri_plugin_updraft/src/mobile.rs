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
    microphone: bool,
}

#[derive(Serialize)]
struct StartSoundArgs<'a> {
    blocks: &'a Channel,
}

#[derive(Serialize)]
struct KeepSoundArgs {
    enabled: bool,
}

#[derive(Deserialize)]
struct MicrophoneAccess {
    granted: bool,
}

#[derive(Serialize)]
struct StartBarometerArgs {
    samples: Channel,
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
struct RevokeFileAccessArgs<'a> {
    path: &'a std::path::Path,
}

#[derive(Deserialize)]
struct PublicFolder {
    path: Option<std::path::PathBuf>,
}

#[derive(Serialize)]
struct DocumentDisplayNameArgs<'a> {
    uri: &'a str,
}

#[derive(Deserialize)]
struct DocumentDisplayName {
    name: Option<String>,
}

#[derive(Serialize)]
struct CreateSigningKeyArgs<'a> {
    alias: &'a str,
    challenge: &'a str,
}

#[derive(Serialize)]
struct SigningKeyArgs<'a> {
    alias: &'a str,
}

#[derive(Deserialize)]
struct SigningKeyCertificates {
    certificates: Vec<String>,
}

#[derive(Serialize)]
struct SignArgs<'a> {
    alias: &'a str,
    message: &'a str,
}

#[derive(Deserialize)]
struct SignatureOfMessage {
    signature: String,
}

#[derive(Deserialize)]
struct SigningKeyAliases {
    aliases: Vec<String>,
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

    /// Returns the names of the phone, of its GNSS receiver, and of its barometer, and its Android
    /// version.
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

    /// Returns the folder of the app on the shared storage, which other apps and a computer can reach.
    ///
    /// Android creates the folder. Returns `None` when the shared storage is not mounted.
    ///
    /// # Errors
    ///
    /// Fails if the plugin cannot answer.
    pub fn public_folder(&self) -> crate::Result<Option<std::path::PathBuf>> {
        let folder: PublicFolder = self.0.run_mobile_plugin("publicFolder", ())?;
        Ok(folder.path)
    }

    /// Ends the access that other apps got to a file in the [public folder](Self::public_folder()).
    ///
    /// # Errors
    ///
    /// Fails if the file is in another folder, if the shared storage is not mounted, or if the plugin cannot
    /// answer.
    pub fn revoke_file_access(&self, path: &std::path::Path) -> crate::Result<()> {
        self.0
            .run_mobile_plugin("revokeFileAccess", RevokeFileAccessArgs { path })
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

    /// Returns whether the app has access to the microphone. This is never `None` on Android.
    ///
    /// # Errors
    ///
    /// Fails if the plugin cannot answer.
    pub fn microphone_access(&self) -> crate::Result<Option<bool>> {
        let access: MicrophoneAccess = self.0.run_mobile_plugin("microphoneAccess", ())?;
        Ok(Some(access.granted))
    }

    /// Sends the sound of the microphone as [`crate::SoundBlock`]s on `blocks` until
    /// [`Self::stop_sound()`].
    ///
    /// This shows no permission prompt. Without the permission, the sound starts with a later
    /// [`Self::resume_session()`]. A sound that already runs continues on its channel. After an error
    /// of the microphone, the plugin starts it again.
    ///
    /// # Errors
    ///
    /// Fails if Android refuses the foreground service.
    pub fn start_sound(&self, blocks: &Channel) -> crate::Result<()> {
        self.0
            .run_mobile_plugin("startSound", StartSoundArgs { blocks })
            .map_err(Into::into)
    }

    /// Stops the sound of [`Self::start_sound()`].
    ///
    /// # Errors
    ///
    /// Fails if the plugin cannot answer.
    pub fn stop_sound(&self) -> crate::Result<()> {
        self.0
            .run_mobile_plugin("stopSound", ())
            .map_err(Into::into)
    }

    /// Sets whether the plugin keeps the last minute of the sound from [`Self::start_sound()`].
    ///
    /// It keeps the sound in memory. Each segment of [`Self::start_audio()`] then starts with it.
    ///
    /// # Errors
    ///
    /// Fails if the plugin cannot answer.
    pub fn keep_sound(&self, enabled: bool) -> crate::Result<()> {
        self.0
            .run_mobile_plugin("keepSound", KeepSoundArgs { enabled })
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
    /// The session also runs if the internal GPS does not. With `microphone`, the permission prompts
    /// also ask for the microphone. The session runs whatever the pilot answers.
    ///
    /// # Errors
    ///
    /// Fails if Android refuses the foreground service.
    pub fn start_session(
        &self,
        fixes: Channel,
        quit_requests: Channel,
        microphone: bool,
    ) -> crate::Result<crate::InternalGpsStatus> {
        self.0
            .run_mobile_plugin(
                "startSession",
                StartSessionArgs {
                    fixes,
                    quit_requests,
                    microphone,
                },
            )
            .map_err(Into::into)
    }

    /// Repeats [`Self::start_session()`] with its channels when the pilot returns to the app.
    ///
    /// This starts the internal GPS if the pilot allowed location in the meantime, and the sound
    /// of [`Self::start_sound()`] if the pilot allowed the microphone. It shows no permission
    /// prompts. Returns `None` if the internal GPS and the session had nothing to start, for example
    /// while the pilot still answers the prompts of the first start.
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

    /// Sends the samples of the internal barometer on `samples` for the life of
    /// the process.
    ///
    /// Each message is one batch of samples as JSON. A device without a
    /// barometer sends none.
    ///
    /// # Errors
    ///
    /// Fails if Android refuses the listener.
    pub fn start_barometer(&self, samples: Channel) -> crate::Result<()> {
        self.0
            .run_mobile_plugin("startBarometer", StartBarometerArgs { samples })
            .map_err(Into::into)
    }

    /// Creates a P-384 key in the secure hardware of the phone, with certificates from Google.
    ///
    /// This normally takes less than 1 s, but it can block for about 20 s. A phone that cannot get the
    /// certificates can use its factory key without an error, so the caller must check the
    /// [certificates](Self::signing_key_certificates()).
    ///
    /// # Errors
    ///
    /// Fails if the phone cannot create the key, or if no activity exists.
    pub fn create_signing_key(&self, alias: &str, challenge: &str) -> crate::Result<()> {
        let args = CreateSigningKeyArgs { alias, challenge };
        self.0
            .run_mobile_plugin("createSigningKey", args)
            .map_err(Into::into)
    }

    /// Returns the certificates of a key in DER form as Base64, from the one of the key to the root.
    ///
    /// Returns `None` if the key does not exist.
    ///
    /// # Errors
    ///
    /// Fails if the keystore cannot answer, or if no activity exists.
    pub fn signing_key_certificates(&self, alias: &str) -> crate::Result<Option<Vec<String>>> {
        let args = SigningKeyArgs { alias };
        let result: Option<SigningKeyCertificates> =
            self.0.run_mobile_plugin("signingKeyCertificates", args)?;
        Ok(result.map(|it| it.certificates))
    }

    /// Returns the ECDSA signature of a message with SHA-384, in DER form as Base64.
    ///
    /// Returns `None` if the key does not exist.
    ///
    /// # Errors
    ///
    /// Fails if the keystore cannot answer, or if no activity exists.
    pub fn sign(&self, alias: &str, message: &str) -> crate::Result<Option<String>> {
        let args = SignArgs { alias, message };
        let result: Option<SignatureOfMessage> = self.0.run_mobile_plugin("sign", args)?;
        Ok(result.map(|it| it.signature))
    }

    /// Returns the aliases of all keys of the app.
    ///
    /// Android hides some errors of the keystore, so a key can exist although its alias is missing.
    ///
    /// # Errors
    ///
    /// Fails if the keystore cannot answer, or if no activity exists.
    pub fn signing_key_aliases(&self) -> crate::Result<Vec<String>> {
        let result: SigningKeyAliases = self.0.run_mobile_plugin("signingKeyAliases", ())?;
        Ok(result.aliases)
    }

    /// Deletes a key. A missing key is no error.
    ///
    /// # Errors
    ///
    /// Fails if the keystore cannot answer, or if no activity exists.
    pub fn delete_signing_key(&self, alias: &str) -> crate::Result<()> {
        self.0
            .run_mobile_plugin("deleteSigningKey", SigningKeyArgs { alias })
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
