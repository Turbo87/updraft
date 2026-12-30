package aero.updraft.mobile

import android.os.Build
import app.tauri.Logger
import app.tauri.annotation.InvokeArg
import app.tauri.plugin.Channel
import java.io.File
import java.io.IOException
import java.io.RandomAccessFile

@InvokeArg
class StartAudioArgs {
    lateinit var path: String
    lateinit var segment: String
    lateinit var application: String
    lateinit var events: Channel
    var previousBytes: Long = 0
}

internal class AudioLimit(val reason: String) : IOException(reason)

/** Includes the open debug file and all previous segments in the same budget. */
internal fun remainingAudioBytes(used: Long, free: Long, pending: Int): Long {
    val budget = 1_000_000_000L - used
    val space = free - 500_000_000L
    if (pending > minOf(budget, space)) {
        throw AudioLimit(if (budget <= space) "budget" else "reserve")
    }
    return minOf(budget, space) - pending
}

/**
 * Writes the sound of the microphone to one segment. The segment starts with the sound in [history].
 *
 * [onEnded] gets the final event after the file is closed, on the microphone thread.
 */
internal class MicrophoneRecording(
    private val args: StartAudioArgs,
    private var history: SoundHistory? = null,
    private val onEnded: (event: Map<String, Any?>) -> Unit
) : MicrophoneListener {
    private val data = File(args.path)
    private val segment = File(data.parentFile, args.segment)
    private val partial = File(data.parentFile, "${args.segment}.part")
    private var output: RandomAccessFile? = null
    private var encoder: FlacWriter? = null
    private var queue: SoundQueue? = null
    /** The first frame of the microphone that belongs to this segment. */
    private var firstFrame = 0L
    private var bytes = 0L
    private var frames = 0L
    private var reportAt = 0L
    private var warned = false

    private fun remaining(pending: Int): Long {
        val used = args.previousBytes + data.length() + bytes
        return remainingAudioBytes(used, data.usableSpace, pending)
    }

    fun event(state: String, time: FrameTime? = null, low: Boolean = false) = mapOf(
        "state" to state,
        "segment" to args.segment,
        "frames" to frames,
        "bytes" to bytes,
        "low" to low,
        "timeNanos" to (time?.nanoTime ?: System.nanoTime()),
        "captureFrame" to time?.let { it.frame - firstFrame }
    )

    override fun onSound(sound: Sound): String? {
        sound.problem?.let { return it }
        val queue = queue ?: queueHistory(sound).also { queue = it }
        val remaining = try {
            remaining(FINISH_RESERVE + queue.bytes + sound.size)
        } catch (limit: AudioLimit) {
            this.queue = null
            return limit.reason
        }
        val encoder = encoder ?: open(sound)
        queue.add(sound.samples, sound.size)
        frames = encoder.frames
        val low = remaining <= 100_000_000L
        if (frames >= reportAt || low != warned) {
            // The microphone can still report a frame from before this segment.
            val time = sound.input.time()?.takeIf { it.frame >= firstFrame }
            args.events.sendObject(event("recording", time, low))
            reportAt = frames + SAMPLE_RATE
            warned = low
        }
        return null
    }

    private fun queueHistory(sound: Sound): SoundQueue {
        val earlier = history?.before(sound.firstFrame).orEmpty()
        // The queue has the blocks now. The history can end before this recording.
        history = null
        firstFrame = sound.firstFrame - earlier.sumOf { it.size } / 2
        return SoundQueue(earlier) { checkNotNull(encoder).append(it, it.size) }
    }

    private fun open(sound: Sound): FlacWriter {
        check(!segment.exists() && partial.createNewFile())
        val output = RandomAccessFile(partial, "rw")
        this.output = output
        val tags = listOf(
            "MANUFACTURER=${Build.MANUFACTURER}",
            "MODEL=${Build.MODEL}",
            "ANDROID_VERSION=${Build.VERSION.RELEASE}",
            "APPLICATION=${args.application}",
            "AUDIO_SOURCE=${sound.input.audioSource}"
        )
        val encoder = FlacWriter(tags) { block ->
            remaining(block.size)
            output.write(block)
            bytes += block.size
        }
        this.encoder = encoder
        encoder.start()
        return encoder
    }

    override fun onEnd(state: String) {
        val result = try {
            close(isComplete = state != "failed")
            state
        } catch (limit: AudioLimit) {
            limit.reason
        } catch (error: Exception) {
            Logger.error("Updraft", "Could not finish the microphone recording", error)
            "failed"
        }
        onEnded(event(result))
    }

    /** Closes the file. A file that is not complete keeps its `.part` suffix. */
    private fun close(isComplete: Boolean) {
        val output = output ?: return
        output.use {
            encoder?.use {
                if (isComplete) {
                    // A stop waits only 1.5 s for the closed file.
                    queue?.flush(deadline = System.nanoTime() + 500_000_000)
                    frames = it.frames
                    it.finish(output)
                }
            }
        }
        if (isComplete) check(partial.renameTo(segment))
    }

    private companion object {
        // Leave room for queued PCM, the last FLAC block, and file metadata.
        const val FINISH_RESERVE = 131_072
    }
}
