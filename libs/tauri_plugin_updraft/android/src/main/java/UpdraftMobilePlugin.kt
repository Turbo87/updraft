package aero.updraft.mobile

import android.Manifest
import android.app.Activity
import android.location.LocationManager
import android.net.Uri
import android.provider.OpenableColumns
import app.tauri.plugin.JSObject
import android.os.Build
import android.util.Base64
import app.tauri.Logger
import app.tauri.PermissionState
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Channel
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.Plugin
import java.io.File

private const val MICROPHONE_ALIAS = "microphone"
private const val LOCATION_ALIAS = "location"
private const val NEARBY_DEVICES_ALIAS = "nearbyDevices"
private const val NOTIFICATIONS_ALIAS = "notifications"

internal data class SourcePermissions(val location: Boolean, val spp: Boolean)

internal enum class StartupStage {
    Location,
    NearbyDevices,
    Microphone,
    Notifications,
    Finalize
}

internal sealed class StartupAction {
    object RequestLocation : StartupAction()
    object RequestNearbyDevices : StartupAction()
    object RequestMicrophone : StartupAction()
    object RequestNotifications : StartupAction()
    data class StartService(val sources: SourcePermissions) : StartupAction()
}

internal fun sourcePermissions(
    locationGranted: Boolean,
    nearbyDevicesGranted: Boolean,
    sdkInt: Int
): SourcePermissions = SourcePermissions(
    location = locationGranted,
    spp = sdkInt < Build.VERSION_CODES.S || nearbyDevicesGranted
)

/**
 * Returns the next step of the session start from [stage].
 *
 * [needsMicrophone] is true if the engine noise measurement is on and has no permission yet.
 */
internal fun startupAction(
    stage: StartupStage,
    sources: SourcePermissions,
    notificationsGranted: Boolean,
    sdkInt: Int,
    needsMicrophone: Boolean = false
): StartupAction = when (stage) {
    StartupStage.Location -> {
        if (!sources.location) {
            StartupAction.RequestLocation
        } else {
            startupAction(
                StartupStage.NearbyDevices,
                sources,
                notificationsGranted,
                sdkInt,
                needsMicrophone
            )
        }
    }
    StartupStage.NearbyDevices -> {
        if (!sources.spp) {
            StartupAction.RequestNearbyDevices
        } else {
            startupAction(
                StartupStage.Microphone,
                sources,
                notificationsGranted,
                sdkInt,
                needsMicrophone
            )
        }
    }
    StartupStage.Microphone -> {
        if (needsMicrophone) {
            StartupAction.RequestMicrophone
        } else {
            startupAction(StartupStage.Notifications, sources, notificationsGranted, sdkInt)
        }
    }
    StartupStage.Notifications -> {
        if (sdkInt >= Build.VERSION_CODES.TIRAMISU && !notificationsGranted) {
            StartupAction.RequestNotifications
        } else {
            startupAction(StartupStage.Finalize, sources, notificationsGranted, sdkInt)
        }
    }
    StartupStage.Finalize -> StartupAction.StartService(sources)
}

@InvokeArg
class DocumentDisplayNameArgs {
    lateinit var uri: String
}

@InvokeArg
class ShareFilesArgs {
    lateinit var paths: List<String>
    lateinit var mimeType: String
    lateinit var label: String
}

@InvokeArg
class RevokeFileAccessArgs {
    lateinit var path: String
}

@InvokeArg
class StartSessionArgs {
    lateinit var fixes: Channel
    lateinit var quitRequests: Channel
    var microphone: Boolean = false
}

@InvokeArg
class StartSoundArgs {
    lateinit var blocks: Channel
}

@InvokeArg
class KeepSoundArgs {
    var enabled: Boolean = false
}

@InvokeArg
class StartBarometerArgs {
    lateinit var samples: Channel
}

@InvokeArg
class StartNetworkReportsArgs {
    lateinit var reports: Channel
}

@InvokeArg
class StartSppAttemptArgs {
    lateinit var address: String
    lateinit var serviceUuid: String
    lateinit var events: Channel
}

@InvokeArg
class CreateSigningKeyArgs {
    lateinit var alias: String
    lateinit var challenge: String
}

@InvokeArg
class SigningKeyArgs {
    lateinit var alias: String
}

@InvokeArg
class SignArgs {
    lateinit var alias: String
    lateinit var message: String
}

@InvokeArg
class CancelSppAttemptArgs {
    var connectionId: Long? = null
}

@TauriPlugin(
    permissions = [
        // Both, because Android 12 ignores a request for the fine permission
        // on its own. The alias is granted only when the pilot answers the one
        // dialog with "precise": an approximate position cannot fly a glider.
        Permission(
            strings = [
                Manifest.permission.ACCESS_FINE_LOCATION,
                Manifest.permission.ACCESS_COARSE_LOCATION
            ],
            alias = LOCATION_ALIAS
        ),
        Permission(strings = [Manifest.permission.RECORD_AUDIO], alias = MICROPHONE_ALIAS),
        Permission(strings = [Manifest.permission.BLUETOOTH_CONNECT], alias = NEARBY_DEVICES_ALIAS),
        Permission(strings = [Manifest.permission.POST_NOTIFICATIONS], alias = NOTIFICATIONS_ALIAS)
    ]
)
class UpdraftMobilePlugin(activity: Activity) : Plugin(activity) {
    /**
     * The context a session is started and stopped through.
     *
     * Deliberately not the activity the plugin was built from. That activity is
     * destroyed when the pilot swipes the app away, while the plugin instance
     * survives: tauri's `PluginManager.onActivityCreate` returns early once its
     * activity slot is set, so it is never re-pointed at the replacement. A
     * session outlives any one activity, so it has to be reached through the
     * one context that does too.
     */
    private val application = activity.application
    private val keystoreThread = KeystoreThread()

    init {
        PublicFolderLock.shareWithRust()
    }

    @Command
    fun documentDisplayName(invoke: Invoke) {
        val args = invoke.parseArgs(DocumentDisplayNameArgs::class.java)
        try {
            val cursor = application.contentResolver.query(
                Uri.parse(args.uri), arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null
            )
            val name = documentDisplayName(cursor)
            val result = JSObject()
            result.put("name", name ?: org.json.JSONObject.NULL)
            invoke.resolve(result)
        } catch (error: Exception) {
            invoke.reject("Could not read document display name: $error", error)
        }
    }

    /**
     * Resolves with the names of the phone, of its GNSS receiver, and of its barometer, and with its
     * Android version.
     *
     * Rust waits for the answer during the app start, so this must not wait for the pilot.
     */
    @Command
    fun phoneInfo(invoke: Invoke) {
        val manager = application.getSystemService(LocationManager::class.java)
        val receiver =
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) manager?.gnssHardwareModelName
            else null
        val barometer = findBarometer(application)?.let {
            JSObject().put("manufacturer", it.vendor).put("name", it.name)
        }
        invoke.resolve(
            JSObject()
                .put("manufacturer", Build.MANUFACTURER)
                .put("model", Build.MODEL)
                .put("androidVersion", Build.VERSION.RELEASE)
                .put("gnssReceiver", receiver ?: org.json.JSONObject.NULL)
                .put("barometer", barometer ?: org.json.JSONObject.NULL)
        )
    }

    @Command
    fun requestMicrophone(invoke: Invoke) {
        if (getPermissionState(MICROPHONE_ALIAS) == PermissionState.GRANTED) {
            invoke.resolve()
        } else {
            requestPermissionForAlias(MICROPHONE_ALIAS, invoke, "microphoneResult")
        }
    }

    @PermissionCallback
    fun microphoneResult(invoke: Invoke) {
        if (getPermissionState(MICROPHONE_ALIAS) == PermissionState.GRANTED) {
            invoke.resolve()
        } else {
            invoke.reject("Microphone permission denied")
        }
    }

    @Command
    fun microphoneAccess(invoke: Invoke) {
        invoke.resolve(JSObject().put("granted", application.hasMicrophoneAccess()))
    }

    /**
     * Sends the sound of the microphone for the engine noise level until [stopSound].
     *
     * Shows no permission prompt. Without the permission, the sound starts when the pilot returns to
     * the app after granting it.
     */
    @Command
    fun startSound(invoke: Invoke) {
        val blocks = invoke.parseArgs(StartSoundArgs::class.java).blocks
        EngineNoiseSound.start(application, blocks) { failure ->
            if (failure == null) {
                invoke.resolve()
            } else {
                invoke.reject("Could not start the microphone: $failure")
            }
        }
    }

    @Command
    fun stopSound(invoke: Invoke) {
        EngineNoiseSound.stop()
        invoke.resolve()
    }

    /** Sets whether [EngineNoiseSound] keeps the last minute of the sound from [startSound]. */
    @Command
    fun keepSound(invoke: Invoke) {
        EngineNoiseSound.keepHistory(invoke.parseArgs(KeepSoundArgs::class.java).enabled)
        invoke.resolve()
    }

    @Command
    fun startAudio(invoke: Invoke) {
        val args = invoke.parseArgs(StartAudioArgs::class.java)
        MicrophoneRecordings.start(application, args, invoke)
    }

    @Command
    fun stopAudio(invoke: Invoke) {
        MicrophoneRecordings.stop(invoke)
    }

    @Command
    fun shareFiles(invoke: Invoke) {
        val args = invoke.parseArgs(ShareFilesArgs::class.java)
        try {
            shareFiles(application, args.paths, args.mimeType, args.label)
            invoke.resolve()
        } catch (error: Exception) {
            invoke.reject("Could not share the files", error)
        }
    }

    /** Resolves with the path of the [publicFolder], or with null if the shared storage is not mounted. */
    @Command
    fun publicFolder(invoke: Invoke) {
        val path = publicFolder(application)?.path
        invoke.resolve(JSObject().put("path", path ?: org.json.JSONObject.NULL))
    }

    /** Ends the access of other apps to a file in the [publicFolder]. */
    @Command
    fun revokeFileAccess(invoke: Invoke) {
        val args = invoke.parseArgs(RevokeFileAccessArgs::class.java)
        try {
            val root = checkNotNull(publicFolder(application)) { "The shared storage is not mounted" }
            val file = File(args.path)
            require(file.startsWith(root)) { "The file is not in the public folder" }
            revokeFileAccess(application, documentId(root, file), file)
            invoke.resolve()
        } catch (error: Exception) {
            invoke.reject("Could not revoke the access to the file: $error", error)
        }
    }

    /** Returns the current bonded Bluetooth devices without starting discovery. */
    @Command
    fun bondedBluetoothDevices(invoke: Invoke) {
        val result = queryBondedBluetoothDevices(
            application,
            Build.VERSION.SDK_INT,
            getPermissionState(NEARBY_DEVICES_ALIAS) == PermissionState.GRANTED
        )
        invoke.resolve(result.toJsObject())
    }

    /**
     * Starts a session after the permission prompts.
     *
     * The session also starts if the pilot denies every prompt, because TCP
     * devices need no permission.
     *
     * Resolves with the [InternalGpsStatus] once the service is in the
     * foreground. SPP attempts start separately.
     */
    @Command
    fun startSession(invoke: Invoke) {
        advanceStartup(invoke, StartupStage.Location)
    }

    /**
     * Repeats the session start when the pilot returns to the app, and starts the sound of
     * [startSound] if it does not run.
     *
     * Shows no permission prompts. Resolves with the [InternalGpsStatus], or
     * without a value if there was nothing to start.
     */
    @Command
    fun resumeSession(invoke: Invoke) {
        EngineNoiseSound.resume(application) { failure ->
            if (failure != null) Logger.error("Updraft", "Could not start the microphone", failure)
        }
        val location = currentSourcePermissions().location
        SessionService.resume(application, location) { result ->
            result.fold(
                onSuccess = { if (it == null) invoke.resolve() else invoke.resolve(it.toJsObject()) },
                onFailure = { invoke.reject(it.toString(), "serviceStartFailed") }
            )
        }
    }

    /** Resolves with the current [InternalGpsStatus], or without a value if it is not known. */
    @Command
    fun internalGpsStatus(invoke: Invoke) {
        val status = SessionService.internalGps(application, currentSourcePermissions().location)
        if (status == null) invoke.resolve() else invoke.resolve(status.toJsObject())
    }

    @Command
    fun stopSession(invoke: Invoke) {
        SessionService.stop(application)
        invoke.resolve()
    }

    /**
     * Stops the session and ends the process.
     *
     * Resolves before the exit, so the caller learns that the command arrived
     * rather than losing its response to the process ending.
     */
    @Command
    fun quit(invoke: Invoke) {
        invoke.resolve()
        SessionService.quit(application)
    }

    /**
     * Reports the default network for the life of the process.
     *
     * This does not depend on a session, because downloads also run without one.
     */
    @Command
    fun startNetworkReports(invoke: Invoke) {
        val reports = invoke.parseArgs(StartNetworkReportsArgs::class.java).reports
        try {
            NetworkSource(application, reports).start()
            invoke.resolve()
        } catch (error: Exception) {
            invoke.reject("Could not observe the default network", error)
        }
    }

    /**
     * Sends the samples of the barometer for the life of the process.
     *
     * Android sends none in the background without the foreground service of a session. A device
     * without a barometer is no error.
     */
    @Command
    fun startBarometer(invoke: Invoke) {
        val samples = invoke.parseArgs(StartBarometerArgs::class.java).samples
        try {
            findBarometer(application)?.let { BarometerSource(application, it, samples).start() }
            invoke.resolve()
        } catch (error: Exception) {
            invoke.reject("Could not start the barometer", error)
        }
    }

    /** Resolves without a value when the key exists, which can take about 20 s. */
    @Command
    fun createSigningKey(invoke: Invoke) = withKeystore(invoke) {
        val args = invoke.parseArgs(CreateSigningKeyArgs::class.java)
        SigningKeys.create(args.alias, args.challenge)
        null
    }

    /** Resolves with the certificates in Base64, or without a value if the key does not exist. */
    @Command
    fun signingKeyCertificates(invoke: Invoke) = withKeystore(invoke) {
        val certificates = SigningKeys.certificates(invoke.parseArgs(SigningKeyArgs::class.java).alias)
        certificates?.let { JSObject().put("certificates", JSArray(it.map(::base64))) }
    }

    /** Resolves with the signature in Base64, or without a value if the key does not exist. */
    @Command
    fun sign(invoke: Invoke) = withKeystore(invoke) {
        val args = invoke.parseArgs(SignArgs::class.java)
        SigningKeys.sign(args.alias, args.message)?.let { JSObject().put("signature", base64(it)) }
    }

    /** Resolves with the aliases of all keys of the app. */
    @Command
    fun signingKeyAliases(invoke: Invoke) = withKeystore(invoke) {
        JSObject().put("aliases", JSArray(SigningKeys.aliases()))
    }

    @Command
    fun deleteSigningKey(invoke: Invoke) = withKeystore(invoke) {
        SigningKeys.delete(invoke.parseArgs(SigningKeyArgs::class.java).alias)
        null
    }

    @Command
    fun startSppAttempt(invoke: Invoke) {
        if (
            Build.VERSION.SDK_INT >= Build.VERSION_CODES.S &&
            getPermissionState(NEARBY_DEVICES_ALIAS) != PermissionState.GRANTED
        ) {
            invoke.reject("Nearby Devices permission is not granted", "permissionDenied")
            return
        }

        val args = invoke.parseArgs(StartSppAttemptArgs::class.java)
        SessionService.startSppAttempt(
            application,
            SppRequest(args.address, args.serviceUuid, args.events) { failure ->
                if (failure == null) {
                    invoke.resolve()
                } else {
                    invoke.reject(failure.toString(), "sppStartFailed")
                }
            }
        )
    }

    @Command
    fun cancelSppAttempt(invoke: Invoke) {
        val connectionId = invoke.parseArgs(CancelSppAttemptArgs::class.java).connectionId
        if (connectionId == null) {
            invoke.reject("SPP connection ID is missing", "invalidArgs")
            return
        }
        val failure = SessionService.cancelSppAttempt(connectionId)
        if (failure == null) {
            invoke.resolve()
        } else {
            invoke.reject(failure.toString(), "sppCancelFailed")
        }
    }

    /**
     * Continues to the independent Nearby Devices request after the location
     * prompt, whether or not Android granted precise location.
     */
    @PermissionCallback
    fun locationPermissionResult(invoke: Invoke) {
        advanceStartup(invoke, StartupStage.NearbyDevices)
    }

    /**
     * Continues to the microphone request after the Nearby Devices prompt,
     * whether or not Android granted Bluetooth access.
     */
    @PermissionCallback
    fun nearbyDevicesPermissionResult(invoke: Invoke) {
        advanceStartup(invoke, StartupStage.Microphone)
    }

    /**
     * Continues to the optional notification request after the microphone
     * prompt. Without the permission, the IGC files have no engine noise level.
     */
    @PermissionCallback
    fun microphonePermissionResult(invoke: Invoke) {
        advanceStartup(invoke, StartupStage.Notifications)
    }

    /**
     * Starts the session whatever the pilot answered.
     *
     * Refusing the notification only costs its visibility.
     */
    @PermissionCallback
    fun notificationPermissionResult(invoke: Invoke) {
        advanceStartup(invoke, StartupStage.Finalize)
    }

    private fun advanceStartup(invoke: Invoke, stage: StartupStage) {
        val args = invoke.parseArgs(StartSessionArgs::class.java)
        when (
            val action = startupAction(
                stage,
                currentSourcePermissions(),
                notificationsGranted(),
                Build.VERSION.SDK_INT,
                needsMicrophone = args.microphone && !application.hasMicrophoneAccess()
            )
        ) {
            StartupAction.RequestLocation ->
                requestPermissionForAlias(LOCATION_ALIAS, invoke, "locationPermissionResult")
            StartupAction.RequestNearbyDevices ->
                requestPermissionForAlias(
                    NEARBY_DEVICES_ALIAS,
                    invoke,
                    "nearbyDevicesPermissionResult"
                )
            StartupAction.RequestMicrophone ->
                requestPermissionForAlias(MICROPHONE_ALIAS, invoke, "microphonePermissionResult")
            StartupAction.RequestNotifications ->
                requestPermissionForAlias(
                    NOTIFICATIONS_ALIAS,
                    invoke,
                    "notificationPermissionResult"
                )
            is StartupAction.StartService -> startService(invoke, args, action.sources)
        }
    }

    private fun startService(invoke: Invoke, args: StartSessionArgs, sources: SourcePermissions) {
        SessionService.start(
            application,
            args.fixes,
            args.quitRequests,
            sources.location
        ) { result ->
            result.fold(
                onSuccess = { invoke.resolve(it.toJsObject()) },
                onFailure = { invoke.reject(it.toString(), "serviceStartFailed") }
            )
        }
    }

    /**
     * Resolves with the object from [task], or without a value if it returns null.
     *
     * Tauri does not catch the exceptions of another thread. Without an answer, the thread in Rust
     * would wait forever.
     */
    private fun withKeystore(invoke: Invoke, task: () -> JSObject?) {
        keystoreThread.run(task) { result ->
            result.fold(
                onSuccess = { if (it == null) invoke.resolve() else invoke.resolve(it) },
                onFailure = { invoke.reject(it.describe(), "keystoreFailed") }
            )
        }
    }

    private fun base64(bytes: ByteArray): String = Base64.encodeToString(bytes, Base64.NO_WRAP)

    private fun currentSourcePermissions(): SourcePermissions = sourcePermissions(
        locationGranted = getPermissionState(LOCATION_ALIAS) == PermissionState.GRANTED,
        nearbyDevicesGranted = getPermissionState(NEARBY_DEVICES_ALIAS) == PermissionState.GRANTED,
        sdkInt = Build.VERSION.SDK_INT
    )

    private fun notificationsGranted(): Boolean =
        getPermissionState(NOTIFICATIONS_ALIAS) == PermissionState.GRANTED
}
