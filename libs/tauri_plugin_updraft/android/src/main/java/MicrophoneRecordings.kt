package aero.updraft.mobile

import android.content.Context
import app.tauri.plugin.Invoke
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

/** Starts and stops the microphone recordings. At most one is open. */
internal object MicrophoneRecordings {
    @Volatile private var current: OpenRecording? = null
    @Volatile private var lastResult: Map<String, Any?>? = null

    private class OpenRecording(context: Context, args: StartAudioArgs) {
        val closed = CountDownLatch(1)
        val listener = MicrophoneRecording(args) { result ->
            // A stop command can arrive before Rust receives the final event.
            lastResult = result
            current = null
            closed.countDown()
            MicrophoneService.stop(context)
            args.events.sendObject(result)
        }
    }

    /** The recorder serializes starts and waits for each stop before it opens a new file. */
    fun start(context: Context, args: StartAudioArgs, invoke: Invoke) {
        if (!context.hasMicrophoneAccess()) {
            invoke.resolveObject(MicrophoneRecording(args) {}.event("permission"))
            return
        }
        if (current != null) {
            invoke.reject("A microphone recording is still open")
            return
        }
        lastResult = null
        val recording = OpenRecording(context, args)
        current = recording
        MicrophoneService.start(context, recording.listener) { failure ->
            if (failure == null) {
                invoke.resolve()
            } else {
                current = null
                invoke.reject("Could not start the microphone: $failure")
            }
        }
    }

    /** The notification can request shutdown after Android destroys the activity. */
    fun stopForQuit(onStopped: () -> Unit) {
        val recording = current
        if (recording == null) onStopped() else stop(recording) { onStopped() }
    }

    fun stop(invoke: Invoke) {
        val recording = current
        if (recording == null) {
            val result = lastResult
            if (result == null) invoke.resolve() else invoke.resolveObject(result)
            return
        }
        stop(recording) { isClosed ->
            if (isClosed) {
                invoke.resolveObject(checkNotNull(lastResult))
            } else {
                invoke.reject("The microphone did not stop in time")
            }
        }
    }

    private fun stop(recording: OpenRecording, onComplete: (isClosed: Boolean) -> Unit) {
        MicrophoneService.stopListener(recording.listener)
        Thread({
            onComplete(recording.closed.await(1500, TimeUnit.MILLISECONDS))
        }, "updraft-stop-microphone").start()
    }
}
