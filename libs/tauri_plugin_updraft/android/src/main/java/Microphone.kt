package aero.updraft.mobile

import android.Manifest
import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.PackageManager
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioRecord
import android.media.AudioTimestamp
import android.media.MediaRecorder.AudioSource
import android.os.Build
import app.tauri.Logger
import java.io.Closeable

internal fun Context.hasMicrophoneAccess() =
    checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED

/** The time when the microphone captured a frame, on the clock of `System.nanoTime()`. */
internal class FrameTime(val frame: Long, val nanoTime: Long)

/** An open microphone. It delivers 16-bit mono sound at [SAMPLE_RATE]. */
internal interface MicrophoneInput : Closeable {
    /** The number of the Android audio source. */
    val audioSource: Int

    /** Reads sound into [samples] and returns the number of bytes, or 0 if there is none yet. */
    fun read(samples: ByteArray): Int

    /** Returns the value for [Sound.problem]. */
    fun problem(): String?

    /** Returns the time of a recent frame, or null if Android does not know it. */
    fun time(): FrameTime?
}

/** A block of sound. The next block uses the same memory. */
internal class Sound(val input: MicrophoneInput) {
    val samples = ByteArray(4096)

    /** The number of bytes in [samples] that belong to this block. */
    var size = 0

    /** The number of frames that the microphone delivered before this block. */
    var firstFrame = 0L

    /**
     * The state for [MicrophoneListener.onEnd] while Android withholds the sound, for example during a
     * call, otherwise null.
     *
     * Android then delivers samples of 0. This value is up to 1 s old.
     */
    var problem: String? = null
}

/** Receives sound from a [Microphone], which makes all calls on its own thread. */
internal interface MicrophoneListener {
    /** Returns null to get more sound, or the state for [onEnd]. */
    fun onSound(sound: Sound): String?

    /**
     * Ends the sound. This is the last call.
     *
     * [state] is an audio state of Rust: `stopped` after a request, `permission` without access to the
     * microphone, `gap` after an interruption, `failed` after an error, or a result of [onSound].
     */
    fun onEnd(state: String)
}

/** Shares one microphone between its listeners. The microphone is open only while it has a listener. */
internal class Microphone(private val open: () -> MicrophoneInput) {
    private val lock = Any()

    /** The listeners, each with the state for its requested end or null. */
    private val listeners = mutableMapOf<MicrophoneListener, String?>()
    private var thread: Thread? = null

    fun add(listener: MicrophoneListener) {
        synchronized(lock) {
            listeners[listener] = null
            if (thread == null) {
                thread = Thread(::run, "updraft-microphone").apply { start() }
            }
        }
    }

    /** Requests the end of the sound for one listener. */
    fun stop(listener: MicrophoneListener) {
        synchronized(lock) {
            if (listener in listeners) listeners[listener] = "stopped"
        }
    }

    /** Requests the end of the sound for all listeners, because the service stops. */
    fun interrupt() {
        synchronized(lock) {
            listeners.keys.forEach { listeners[it] = "gap" }
        }
    }

    private fun run() {
        do {
            val state = try {
                open().use(::share)
            } catch (_: SecurityException) {
                "permission"
            } catch (error: Exception) {
                Logger.error("Updraft", "Microphone capture failed", error)
                "failed"
            }
            if (state != null) {
                current().forEach { (listener, requested) -> end(listener, requested ?: state) }
            }
            // A listener can arrive after the last one left.
            val isDone = synchronized(lock) {
                listeners.isEmpty().also { if (it) thread = null }
            }
        } while (!isDone)
    }

    /** Returns null when the last listener left, or the state that ends all listeners. */
    private fun share(input: MicrophoneInput): String? {
        val sound = Sound(input)
        var lastRead = System.nanoTime()
        var checkAt = 0L
        while (true) {
            val listeners = current()
            if (listeners.isEmpty()) return null
            for ((listener, state) in listeners) {
                if (state != null) end(listener, state)
            }

            val now = System.nanoTime()
            if (now - lastRead > 1_000_000_000L) return "gap"
            sound.size = input.read(sound.samples)
            if (sound.size == 0) {
                Thread.sleep(10)
                continue
            }
            lastRead = now
            if (sound.firstFrame >= checkAt) {
                sound.problem = input.problem()
                checkAt = sound.firstFrame + SAMPLE_RATE
            }
            for (listener in listeners.filterValues { it == null }.keys) {
                val state = try {
                    listener.onSound(sound)
                } catch (error: Exception) {
                    Logger.error("Updraft", "Microphone listener failed", error)
                    "failed"
                }
                if (state != null) end(listener, state)
            }
            sound.firstFrame += sound.size / 2
        }
    }

    private fun current() = synchronized(lock) { listeners.toMap() }

    private fun end(listener: MicrophoneListener, state: String) {
        synchronized(lock) { listeners.remove(listener) }
        listener.onEnd(state)
    }
}

/** The microphone of the phone, which starts at once. */
internal class PhoneMicrophone(private val context: Context) : MicrophoneInput {
    private val manager = context.getSystemService(AudioManager::class.java)
    private val record = createRecord()
    override val audioSource get() = record.audioSource

    init {
        try {
            check(record.state == AudioRecord.STATE_INITIALIZED)
            record.startRecording()
            check(record.recordingState == AudioRecord.RECORDSTATE_RECORDING)
        } catch (error: Exception) {
            record.release()
            throw error
        }
    }

    @SuppressLint("MissingPermission")
    private fun createRecord(): AudioRecord {
        if (!context.hasMicrophoneAccess()) throw SecurityException()
        val support = manager.getProperty(AudioManager.PROPERTY_SUPPORT_AUDIO_SOURCE_UNPROCESSED)
        val source = if (support == "true") AudioSource.UNPROCESSED else AudioSource.VOICE_RECOGNITION
        val channel = AudioFormat.CHANNEL_IN_MONO
        val encoding = AudioFormat.ENCODING_PCM_16BIT
        val minimum = AudioRecord.getMinBufferSize(SAMPLE_RATE, channel, encoding)
        check(minimum > 0)
        return AudioRecord(source, SAMPLE_RATE, channel, encoding, maxOf(minimum, SAMPLE_RATE * 2))
    }

    override fun read(samples: ByteArray): Int {
        val count = record.read(samples, 0, samples.size, AudioRecord.READ_NON_BLOCKING)
        check(count >= 0)
        return count
    }

    override fun problem(): String? {
        if (!context.hasMicrophoneAccess() || manager.isMicrophoneMute) return "permission"
        val isSilenced = Build.VERSION.SDK_INT >= 29 &&
            record.activeRecordingConfiguration?.isClientSilenced == true
        return if (isSilenced) "gap" else null
    }

    override fun time(): FrameTime? {
        val stamp = AudioTimestamp()
        val code = record.getTimestamp(stamp, AudioTimestamp.TIMEBASE_MONOTONIC)
        val isKnown = code == AudioRecord.SUCCESS && stamp.nanoTime > 0
        return if (isKnown) FrameTime(stamp.framePosition, stamp.nanoTime) else null
    }

    override fun close() = record.release()
}
