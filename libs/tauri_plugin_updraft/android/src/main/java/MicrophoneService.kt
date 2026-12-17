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
                capture.result = result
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
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            getSystemService(NotificationManager::class.java).createNotificationChannel(
                NotificationChannel(channel, "Microphone", NotificationManager.IMPORTANCE_LOW)
            )
        }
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

    override fun onDestroy() {
        running?.recording?.apply {
            interrupted = true
            stopping = true
        }
        super.onDestroy()
    }

    private class Capture(context: Context, val args: StartAudioArgs, val start: Invoke) {
        val recording = MicrophoneRecording(context, args)
        lateinit var thread: Thread
        var result: Map<String, Any?>? = null
    }

    companion object {
        @Volatile private var current: Capture? = null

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
            current = Capture(context, args, invoke)
            try {
                val service = Intent(context, MicrophoneService::class.java)
                ContextCompat.startForegroundService(context, service)
            } catch (error: Exception) {
                current = null
                invoke.reject("Could not start microphone service", error)
            }
        }

        internal fun stop(invoke: Invoke) {
            val capture = current
            if (capture == null) {
                invoke.resolve()
                return
            }
            capture.recording.stopping = true
            Thread({
                capture.thread.join(1500)
                if (capture.thread.isAlive) {
                    invoke.reject("The microphone did not stop in time")
                } else {
                    current = null
                    invoke.resolveObject(checkNotNull(capture.result))
                }
            }, "updraft-stop-microphone").start()
        }
    }
}
