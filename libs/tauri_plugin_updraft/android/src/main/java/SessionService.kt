package aero.updraft.mobile

import android.annotation.SuppressLint
import android.app.ActivityManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat
import app.tauri.Logger
import app.tauri.plugin.Channel
import java.util.concurrent.ConcurrentLinkedQueue
import kotlin.system.exitProcess

/**
 * Returns the foreground service types for a session.
 *
 * The connected device type needs no permission from the pilot. It covers
 * external devices on Bluetooth and on the network.
 */
internal fun foregroundServiceTypes(location: Boolean, microphone: Boolean = false): Int =
    ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE or
        (if (location) ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION else 0) or
        (if (microphone) ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE else 0)

internal const val ACTION_SPP_ATTEMPT = "aero.updraft.mobile.SPP_ATTEMPT"
internal const val ACTION_QUIT = "aero.updraft.mobile.QUIT"

internal fun isQuitRequest(action: String?): Boolean = action == ACTION_QUIT

/**
 * Whether the process ends when the pilot removes the app from the recent apps.
 *
 * [fixes] is null until the pilot answers the permission prompts of the first
 * session start. Android removes an open prompt together with the app and
 * reports no answer, so only a new process can start the session.
 *
 * After a process death, Android can report an earlier removal to the service
 * of the next process. This service is not in the foreground yet, and the new
 * process must continue.
 */
internal fun endsWithTask(isForeground: Boolean, fixes: Channel?): Boolean =
    isForeground && fixes == null

/**
 * Requests a microphone stop before asking Rust to close the debug file.
 *
 * Without a channel, no Rust session exists that can quit. With a channel,
 * the fallback ends the app even if Rust cannot reach the activity.
 */
internal fun requestQuit(
    quitRequests: Channel?,
    quit: () -> Unit,
    stopAudio: (() -> Unit) -> Unit = MicrophoneRecordings::stopForQuit,
    scheduleFallback: (() -> Unit) -> Unit
) {
    if (quitRequests != null) scheduleFallback(quit)
    stopAudio {
        if (quitRequests == null) quit() else quitRequests.sendObject(emptyMap<String, Any>())
    }
}

internal fun sppAttemptConnectionId(
    action: String?,
    hasConnectionId: Boolean,
    connectionId: Long
): Long? = connectionId.takeIf {
    action == ACTION_SPP_ATTEMPT && hasConnectionId
}

internal enum class FailedServiceStart(val startMode: Int) {
    Keep(Service.START_STICKY),
    Stop(Service.START_NOT_STICKY)
}

internal class ForegroundServiceTypeState {
    var current = 0
        private set
    var isForeground = false
        private set

    /** Returns the types for the next start, which keeps the types of the running session. */
    fun requested(location: Boolean, microphone: Boolean = false): Int =
        current or foregroundServiceTypes(location, microphone)

    fun markForeground(types: Int) {
        current = types
        isForeground = true
    }

    fun failedStart(): FailedServiceStart =
        if (isForeground) FailedServiceStart.Keep else FailedServiceStart.Stop

    fun reset() {
        current = 0
        isForeground = false
    }
}

/**
 * Keeps the flight computer running while the pilot is not looking at the app.
 *
 * Android freezes a process once its last activity goes away, which stops
 * navigation. Running in the foreground with a partial wake lock keeps the
 * process scheduled and the CPU awake for the duration of a session.
 */
class SessionService : Service() {
    private var wakeLock: PowerManager.WakeLock? = null
    private var gps: GpsSource? = null
    private val foregroundServiceTypeState = ForegroundServiceTypeState()

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        // A null intent means the system restarted us after the process died.
        // Nothing carried over from the session that was running, so staying up
        // would only hold a notification for a session that no longer exists.
        if (intent == null) {
            Logger.info(TAG, "Restarted without a session to resume, stopping")
            stopSelf()
            return START_NOT_STICKY
        }

        if (isQuitRequest(intent.action)) {
            Logger.info(TAG, "Quit requested from the notification")
            requestQuit(quitRequests, { quit(applicationContext) }) { fallback ->
                Handler(Looper.getMainLooper()).postDelayed(fallback, QUIT_FALLBACK_DELAY_MS)
            }
            return START_STICKY
        }

        val connectionId = sppAttemptConnectionId(
            intent.action,
            intent.hasExtra(EXTRA_SPP_CONNECTION_ID),
            intent.getLongExtra(EXTRA_SPP_CONNECTION_ID, 0)
        )
        if (connectionId != null) {
            return startSppAttempt(connectionId)
        }
        if (intent.action == ACTION_SPP_ATTEMPT) {
            return finishFailedStart()
        }
        if (intent.action == ACTION_MICROPHONE) {
            return startMicrophone()
        }
        if (intent.action != ACTION_START) {
            return START_STICKY
        }
        return startSession(intent)
    }

    private fun startSession(intent: Intent): Int {
        val location = intent.getBooleanExtra(EXTRA_LOCATION, false)
        val failure = doStartForeground(foregroundServiceTypeState.requested(location))
        if (failure != null) {
            reportStart(Result.failure(failure))
            return finishFailedStart()
        }

        acquireWakeLock()
        val status = startInternalGps(location, ::startFixes)
        gpsStatus = status
        reportStart(Result.success(status))
        return START_STICKY
    }

    private fun startSppAttempt(connectionId: Long): Int {
        val request = sppAttemptRegistry.pending(connectionId) ?: return finishFailedStart()
        val failure = doStartForeground(
            foregroundServiceTypeState.requested(location = false)
        )
        if (failure != null) {
            sppAttemptRegistry.abandon(request)
            request.onStarted(failure)
            return finishFailedStart()
        }

        val (_, attempt) = sppAttemptRegistry.activate(connectionId) {
            SppSource(this, it.address, it.serviceUuid, it.events)
        } ?: run {
            request.onStarted(IllegalStateException("SPP attempt reservation was lost"))
            return finishFailedStart()
        }
        Thread(
            {
                try {
                    attempt.run()
                } finally {
                    sppAttemptRegistry.clear(connectionId, attempt)
                }
            },
            "updraft-spp-$connectionId"
        ).start()
        acquireWakeLock()
        request.onStarted(null)
        return START_STICKY
    }

    private fun startMicrophone(): Int {
        val start = microphoneStarts.poll() ?: return finishFailedStart()
        val hasMicrophoneType = Build.VERSION.SDK_INT >= Build.VERSION_CODES.R
        val types = foregroundServiceTypeState.requested(location = false, hasMicrophoneType)
        val failure = doStartForeground(types)
        if (failure != null) {
            start.onStarted(failure)
            return finishFailedStart()
        }

        microphone?.add(start.listener)
        acquireWakeLock()
        start.onStarted(null)
        return START_STICKY
    }

    /** Stops the service unless an earlier start already runs in the foreground. */
    private fun finishFailedStart(): Int {
        val failure = foregroundServiceTypeState.failedStart()
        if (failure == FailedServiceStart.Stop) {
            stopSelf()
        }
        return failure.startMode
    }

    override fun onTaskRemoved(rootIntent: Intent?) {
        if (endsWithTask(foregroundServiceTypeState.isForeground, fixes)) {
            Logger.info(TAG, "App removed before the first session start")
            quit(applicationContext)
        }
    }

    override fun onDestroy() {
        val drained = sppAttemptRegistry.drain()
        val destroyed = IllegalStateException("session service was destroyed")
        drained.pending.forEach { it.onStarted(destroyed) }
        generateSequence(microphoneStarts::poll).forEach { it.onStarted(destroyed) }
        EngineNoiseSound.interrupt()
        microphone?.interrupt()
        drained.active.forEach { active ->
            active.attempt.stop()?.let { failure ->
                Logger.error(
                    TAG,
                    "Could not close SPP connection ${active.request.connectionId} to ${active.request.address}",
                    failure
                )
            }
        }
        gps?.stop()
        gps = null
        gpsStatus = null
        foregroundServiceTypeState.reset()
        releaseWakeLock()
        super.onDestroy()
    }

    /**
     * Points the receiver at the channel the plugin left behind, returning the
     * reason it could not.
     *
     * The session continues without the receiver, because external devices do
     * not need it. The caller reports the reason, so that the failure does not
     * look like a receiver with no signal.
     */
    private fun startFixes(): Exception? {
        if (gps != null) return null

        val channel = fixes ?: return IllegalStateException("no channel to report fixes on")
        val source = GpsSource(this, channel)
        val failure = source.start()
        if (failure == null) {
            gps = source
        }
        return failure
    }

    /**
     * Promotes the service to the foreground, returning the reason it could not
     * be promoted rather than throwing.
     *
     * A refused `startForeground` leaves the service alive as a plain started
     * service instead of raising the usual ANR, so the failure has to travel
     * back to the caller to be distinguishable from a working session.
     */
    private fun doStartForeground(types: Int): Exception? {
        val manager = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        manager.createNotificationChannel(
            NotificationChannel(
                NOTIFICATION_CHANNEL_ID,
                NOTIFICATION_CHANNEL_NAME,
                NotificationManager.IMPORTANCE_LOW
            )
        )

        val notification = buildNotification()
        return try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                startForeground(
                    NOTIFICATION_ID,
                    notification,
                    types
                )
            } else {
                startForeground(NOTIFICATION_ID, notification)
            }
            foregroundServiceTypeState.markForeground(types)
            null
        } catch (e: SecurityException) {
            e
        } catch (e: IllegalStateException) {
            e
        }
    }

    private fun buildNotification(): Notification {
        val launch = packageManager.getLaunchIntentForPackage(packageName)
        val contentIntent = launch?.let {
            PendingIntent.getActivity(
                this,
                0,
                it,
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
            )
        }

        val quitIntent = PendingIntent.getService(
            this,
            0,
            Intent(this, SessionService::class.java).setAction(ACTION_QUIT),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
        )
        // The action does not ask for confirmation, so a locked phone in a
        // pocket or cockpit must not be able to quit.
        val quitAction = NotificationCompat.Action.Builder(
            android.R.drawable.ic_menu_close_clear_cancel,
            NOTIFICATION_QUIT_LABEL,
            quitIntent
        )
            .setAuthenticationRequired(true)
            .build()

        return NotificationCompat.Builder(this, NOTIFICATION_CHANNEL_ID)
            .setContentTitle(NOTIFICATION_TITLE)
            .setContentText(NOTIFICATION_TEXT)
            .setSmallIcon(R.drawable.ic_notification)
            .setPriority(NotificationCompat.PRIORITY_LOW)
            .setOngoing(true)
            .setContentIntent(contentIntent)
            .addAction(quitAction)
            .build()
    }

    // A timeout would end up shorter than some flights, and a flight computer
    // that stops navigating part way through one is worse than a battery hit.
    // The bound is the session itself: the lock goes when the service does, and
    // the ongoing notification is how the pilot sees a session still running.
    @SuppressLint("WakelockTimeout")
    private fun acquireWakeLock() {
        if (wakeLock != null) {
            return
        }
        val power = getSystemService(Context.POWER_SERVICE) as PowerManager
        wakeLock = power.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, WAKE_LOCK_TAG).apply {
            setReferenceCounted(false)
            acquire()
        }
    }

    private fun releaseWakeLock() {
        wakeLock?.takeIf { it.isHeld }?.release()
        wakeLock = null
    }

    private fun reportStart(result: Result<InternalGpsStatus>) {
        val listener = startListener
        startListener = null
        // Without a listener the failure has nowhere else to go: the service
        // was started by something other than the plugin.
        val failure = result.exceptionOrNull()
        if (failure != null && listener == null) {
            Logger.error(TAG, "Could not start in the foreground", failure)
        }
        listener?.invoke(result)
    }

    /** A start of the microphone that waits until the service is in the foreground. */
    private class MicrophoneStart(
        val listener: MicrophoneListener,
        val onStarted: (Exception?) -> Unit
    )

    companion object {
        private val TAG = Logger.tags("SessionService")

        private const val ACTION_START = "aero.updraft.mobile.SESSION_START"
        private const val ACTION_MICROPHONE = "aero.updraft.mobile.MICROPHONE"
        private const val EXTRA_LOCATION = "location"
        private const val EXTRA_SPP_CONNECTION_ID = "sppConnectionId"
        private const val NOTIFICATION_ID = 1
        private const val NOTIFICATION_CHANNEL_ID = "session"
        private const val NOTIFICATION_CHANNEL_NAME = "Flight session"
        private const val NOTIFICATION_TITLE = "Updraft"
        private const val NOTIFICATION_TEXT = "Navigating in the background"
        private const val NOTIFICATION_QUIT_LABEL = "Quit"
        private const val WAKE_LOCK_TAG = "updraft:session"

        /**
         * The time after a notification quit request at which the service
         * ends the process without Rust, in milliseconds.
         *
         * The service waits up to 1.5 s for the microphone. The Rust quit
         * sequence then waits up to 2 s for the end of the IGC log, 2 s for its
         * file, and 2 s for the debug recording.
         */
        private const val QUIT_FALLBACK_DELAY_MS = 8_000L

        /**
         * Reports the outcome of the pending start back to the plugin.
         *
         * `startForegroundService` returns before the service has had a chance
         * to promote itself, so success or failure can only be answered once
         * `onStartCommand` has run.
         */
        @Volatile
        private var startListener: ((Result<InternalGpsStatus>) -> Unit)? = null

        /** The state of the internal GPS after the last start, or null if no session runs. */
        @Volatile
        private var gpsStatus: InternalGpsStatus? = null

        /**
         * The channel the service reports its fixes on.
         *
         * A `Channel` cannot travel in an `Intent`, so the plugin leaves it
         * here for the service to pick up as it starts. Rust reads it for the
         * life of the process, so a later start uses it again.
         */
        @Volatile
        private var fixes: Channel? = null

        /**
         * The channel on which the notification asks Rust to quit.
         *
         * Rust reads it for the life of the process, so the service never
         * clears it.
         */
        @Volatile
        private var quitRequests: Channel? = null

        private val sppAttemptRegistry = SppAttemptRegistry()

        /** The microphone of the phone, or null before its first start. */
        @Volatile
        private var microphone: Microphone? = null
        private val microphoneStarts = ConcurrentLinkedQueue<MicrophoneStart>()

        /**
         * Starts a session that reports every fix on [fixes] and each quit
         * request from the notification on [quitRequests], calling
         * [onStarted] with the state of the internal GPS once the service is
         * in the foreground, or with the reason it could not get there. SPP
         * attempts start separately through [startSppAttempt].
         */
        internal fun start(
            context: Context,
            fixes: Channel,
            quitRequests: Channel,
            location: Boolean,
            onStarted: (Result<InternalGpsStatus>) -> Unit
        ) {
            this.fixes = fixes
            this.quitRequests = quitRequests
            requestStart(context, location, onStarted)
        }

        /**
         * Repeats the start if the session or the internal GPS does not run
         * and can start now, for example because the pilot allowed location in
         * the Android settings.
         *
         * Calls [onStarted] with the outcome, or with null if there is nothing
         * to start. This includes the time before the first [start], while the
         * pilot answers the permission prompts, and the time while a start is
         * pending.
         */
        internal fun resume(
            context: Context,
            location: Boolean,
            onStarted: (Result<InternalGpsStatus?>) -> Unit
        ) {
            val pending = fixes == null || startListener != null
            if (pending || !needsSessionStart(gpsStatus, location)) {
                onStarted(Result.success(null))
            } else {
                requestStart(context, location, onStarted)
            }
        }

        /** Returns the state of the internal GPS, or null if it is not known. */
        internal fun internalGps(context: Context, location: Boolean): InternalGpsStatus? =
            currentInternalGps(gpsStatus, location, isGpsEnabled(context))

        private fun requestStart(
            context: Context,
            location: Boolean,
            onStarted: (Result<InternalGpsStatus>) -> Unit
        ) {
            startListener = onStarted
            val intent = Intent(context, SessionService::class.java)
                .setAction(ACTION_START)
                .putExtra(EXTRA_LOCATION, location)
            try {
                ContextCompat.startForegroundService(context, intent)
            } catch (e: IllegalStateException) {
                startListener = null
                onStarted(Result.failure(e))
            }
        }

        fun stop(context: Context) {
            context.stopService(Intent(context, SessionService::class.java))
        }

        /**
         * Stops the session and ends the process that carries it.
         *
         * The platform performs the exit because Rust cannot wake its event loop
         * after Android removes the window. The service must stop first so
         * Android records the stop before the process exits and does not
         * restart it.
         */
        fun quit(context: Context): Nothing {
            Logger.info(TAG, "Stopping the session and ending the process")
            stop(context)
            finishAppTasks(context)
            exitProcess(0)
        }

        /** Removes the app through `ActivityManager` because the plugin activity can be stale. */
        private fun finishAppTasks(context: Context) {
            val manager = context.getSystemService(ActivityManager::class.java)
            manager.appTasks.forEach { it.finishAndRemoveTask() }
        }

        internal fun startSppAttempt(context: Context, request: SppRequest) {
            if (!sppAttemptRegistry.reserve(request)) {
                request.onStarted(
                    IllegalStateException(
                        "SPP connection ${request.connectionId} already has an attempt"
                    )
                )
                return
            }

            try {
                ContextCompat.startForegroundService(
                    context,
                    Intent(context, SessionService::class.java)
                        .setAction(ACTION_SPP_ATTEMPT)
                        .putExtra(EXTRA_SPP_CONNECTION_ID, request.connectionId)
                )
            } catch (e: IllegalStateException) {
                sppAttemptRegistry.abandon(request)
                request.onStarted(e)
            } catch (e: SecurityException) {
                sppAttemptRegistry.abandon(request)
                request.onStarted(e)
            }
        }

        internal fun cancelSppAttempt(connectionId: Long): Exception? =
            sppAttemptRegistry.cancel(connectionId)

        /**
         * Adds [listener] to the microphone, which runs until its last listener ends.
         *
         * Calls [onStarted] with null when [listener] gets the sound, or with the reason why not.
         */
        internal fun startMicrophone(
            context: Context,
            listener: MicrophoneListener,
            onStarted: (Exception?) -> Unit
        ) {
            microphone = microphone ?: Microphone { PhoneMicrophone(context) }
            val start = MicrophoneStart(listener, onStarted)
            microphoneStarts += start
            val intent = Intent(context, SessionService::class.java).setAction(ACTION_MICROPHONE)
            try {
                ContextCompat.startForegroundService(context, intent)
            } catch (error: Exception) {
                microphoneStarts -= start
                onStarted(error)
            }
        }

        /**
         * Adds [listener] to the microphone again after an interruption.
         *
         * The service already has the microphone type from [startMicrophone].
         */
        internal fun continueMicrophone(listener: MicrophoneListener) {
            microphone?.add(listener)
        }

        internal fun stopMicrophone(listener: MicrophoneListener) {
            microphone?.stop(listener)
        }
    }
}
