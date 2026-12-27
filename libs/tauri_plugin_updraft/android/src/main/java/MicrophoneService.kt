package aero.updraft.mobile

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import app.tauri.plugin.Invoke

/** The microphone can stop independently of the navigation service. */
class MicrophoneService : Service() {
    private var running: Capture? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val capture = current
        if (capture == null || intent == null) {
            stopSelf(startId)
            return START_NOT_STICKY
        }
        try {
            promote()
            running = capture
            capture.thread = Thread({
                val result = capture.recording.record()
                // A stop command can arrive before Rust receives the final event.
                lastResult = result
                current = null
                stopSelf(startId)
                capture.args.events.sendObject(result)
            }, "updraft-microphone").apply { start() }
            capture.start.resolve()
        } catch (error: Exception) {
            current = null
            stopSelf(startId)
            capture.start.reject("Could not start microphone service", error)
        }
        return START_NOT_STICKY
    }

    private fun promote() {
        val channel = "microphone"
        getSystemService(NotificationManager::class.java).createNotificationChannel(
            NotificationChannel(channel, "Microphone", NotificationManager.IMPORTANCE_LOW)
        )
        val notification = NotificationCompat.Builder(this, channel)
            .setContentTitle("Updraft")
            .setContentText("Recording microphone audio")
            .setSmallIcon(R.drawable.ic_notification)
            .setOngoing(true)
            .build()
        val type = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE
        } else 0
        ServiceCompat.startForeground(this, 2, notification, type)
    }

    override fun onTaskRemoved(rootIntent: Intent?) {
        SessionService.onAppRemoved(applicationContext, isForeground = running != null)
    }

    override fun onDestroy() {
        running?.recording?.apply {
            interrupted = true
            stopping = true
        }
        super.onDestroy()
    }

    private class Capture(context: Context, val args: StartAudioArgs, val start: Invoke) {
        val recording = MicrophoneRecording(context, args)
        var thread: Thread? = null

        fun stop(onComplete: (timedOut: Boolean) -> Unit) {
            recording.stopping = true
            val worker = thread
            Thread({
                worker?.join(1500)
                onComplete(worker?.isAlive == true)
            }, "updraft-stop-microphone").start()
        }
    }

    companion object {
        @Volatile private var current: Capture? = null
        private var lastResult: Map<String, Any?>? = null

        /** The recorder serializes starts and waits for each stop before it opens a new file. */
        internal fun start(context: Context, args: StartAudioArgs, invoke: Invoke) {
            if (!context.hasMicrophoneAccess()) {
                invoke.resolveObject(MicrophoneRecording(context, args).event("permission"))
                return
            }
            if (current != null) {
                invoke.reject("A microphone recording is still open")
                return
            }
            lastResult = null
            current = Capture(context, args, invoke)
            try {
                val service = Intent(context, MicrophoneService::class.java)
                ContextCompat.startForegroundService(context, service)
            } catch (error: Exception) {
                current = null
                invoke.reject("Could not start microphone service", error)
            }
        }

        /** The notification can request shutdown after Android destroys the activity. */
        internal fun stopForQuit(onStopped: () -> Unit) {
            val capture = current
            if (capture == null) {
                onStopped()
                return
            }
            capture.stop { onStopped() }
        }

        internal fun stop(invoke: Invoke) {
            val capture = current
            if (capture == null) {
                val result = lastResult
                if (result == null) invoke.resolve() else invoke.resolveObject(result)
                return
            }
            capture.stop { timedOut ->
                if (timedOut) {
                    invoke.reject("The microphone did not stop in time")
                } else {
                    invoke.resolveObject(checkNotNull(lastResult))
                }
            }
        }
    }
}
