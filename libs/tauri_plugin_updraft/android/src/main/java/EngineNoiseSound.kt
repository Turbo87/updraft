package aero.updraft.mobile

import android.content.Context
import android.os.Handler
import android.os.Looper
import app.tauri.plugin.Channel

/**
 * Starts and stops the sound for the engine noise level.
 *
 * All functions must run on the main thread.
 */
internal object EngineNoiseSound {
    /** The time from an interruption of the sound to the next attempt. */
    private const val RETRY_DELAY_MILLIS = 10_000L

    private val handler = Handler(Looper.getMainLooper())

    /** The channel for the sound while Rust wants it, also without access to the microphone. */
    private var blocks: Channel? = null

    /** The running source, or null while the microphone cannot start. */
    private var current: SoundSource? = null

    /** The latest sound for the start of a microphone recording, or null while nobody needs it. */
    @Volatile var history: SoundHistory? = null
        private set

    /** Sets whether [history] has the latest sound. Without it, the earlier sound is lost. */
    fun keepHistory(isEnabled: Boolean) {
        history = if (isEnabled) history ?: SoundHistory() else null
    }

    /** Sends the sound on [blocks] until [stop]. See [resume] for the other parameters. */
    fun start(context: Context, blocks: Channel, onStarted: (Exception?) -> Unit) {
        this.blocks = blocks
        resume(context, onStarted)
    }

    /**
     * Starts the microphone if Rust wants the sound and the microphone does not run, for example
     * because the pilot allowed it in the Android settings.
     *
     * Calls [onStarted] with the reason why the microphone could not start. The value is null after a
     * start, and also if there is nothing to start or no permission.
     */
    fun resume(context: Context, onStarted: (Exception?) -> Unit) {
        val blocks = blocks
        if (blocks == null || current != null || !context.hasMicrophoneAccess()) {
            onStarted(null)
            return
        }
        val source = SoundSource(blocks, history = { history }, onInterrupted = ::retry)
        current = source
        SessionService.startMicrophone(context, source) { failure ->
            if (failure != null && current === source) current = null
            onStarted(failure)
        }
    }

    private fun retry(source: SoundSource) {
        handler.postDelayed({
            if (current === source) SessionService.continueMicrophone(source)
        }, RETRY_DELAY_MILLIS)
    }

    fun stop() {
        blocks = null
        interrupt()
    }

    /** Stops the microphone until the next [resume], because the service stops. */
    fun interrupt() {
        current?.let(SessionService::stopMicrophone)
        current = null
    }
}
