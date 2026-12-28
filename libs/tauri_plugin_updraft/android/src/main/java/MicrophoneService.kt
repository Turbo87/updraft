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

/** The microphone can stop independently of the navigation service. */
class MicrophoneService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val start = pendingStart
        pendingStart = null
        if (start == null || intent == null) {
            stopSelf(startId)
            return START_NOT_STICKY
        }
        try {
            promote()
            microphone?.add(start.listener)
            start.onStarted(null)
        } catch (error: Exception) {
            stopSelf(startId)
            start.onStarted(error)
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
        SessionService.onAppRemoved(applicationContext, isForeground = microphone?.isRunning == true)
    }

    override fun onDestroy() {
        microphone?.interrupt()
        super.onDestroy()
    }

    private class PendingStart(val listener: MicrophoneListener, val onStarted: (Exception?) -> Unit)

    companion object {
        @Volatile private var microphone: Microphone? = null
        @Volatile private var pendingStart: PendingStart? = null

        /** Calls [onStarted] with null when [listener] gets the sound, or with the reason why not. */
        internal fun start(
            context: Context,
            listener: MicrophoneListener,
            onStarted: (Exception?) -> Unit
        ) {
            microphone = microphone ?: Microphone { PhoneMicrophone(context) }
            pendingStart = PendingStart(listener, onStarted)
            try {
                ContextCompat.startForegroundService(context, Intent(context, MicrophoneService::class.java))
            } catch (error: Exception) {
                pendingStart = null
                onStarted(error)
            }
        }

        internal fun stopListener(listener: MicrophoneListener) {
            microphone?.stop(listener)
        }

        internal fun stop(context: Context) {
            context.stopService(Intent(context, MicrophoneService::class.java))
        }
    }
}
