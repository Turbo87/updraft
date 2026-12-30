package aero.updraft.mobile

import android.os.SystemClock
import app.tauri.plugin.Channel
import java.nio.ByteBuffer
import java.util.Base64

/** The size of 0.25 s of sound in bytes. */
private const val SOUND_BLOCK_SIZE = SAMPLE_RATE / 4 * 2

/**
 * Sends the sound of the microphone in blocks on a channel. Rust calculates the engine noise level
 * from it.
 *
 * A block is a JSON object with these fields:
 *
 * - `elapsedRealtimeNanos`: `SystemClock.elapsedRealtimeNanos()` at the end of the block. The time
 *   from the microphone to this app is short for an engine noise level.
 * - `samples`: 0.25 s of 16-bit little-endian mono sound at [SAMPLE_RATE] in Base64.
 *
 * [history] also gets the sound, unless it returns null.
 *
 * [onInterrupted] gets the source when the sound ends without a request, on the microphone thread.
 */
internal class SoundSource(
    private val blocks: Channel,
    private val now: () -> Long = SystemClock::elapsedRealtimeNanos,
    private val history: () -> SoundHistory? = { null },
    private val onInterrupted: (SoundSource) -> Unit
) : MicrophoneListener {
    private val block = ByteBuffer.allocate(SOUND_BLOCK_SIZE)

    /** Continues while Android withholds the sound, because Rust recognizes the silence. */
    override fun onSound(sound: Sound): String? {
        // The level of a block can start a recording, which needs the sound up to the block.
        history()?.append(sound)
        var offset = 0
        while (offset < sound.size) {
            val count = minOf(block.remaining(), sound.size - offset)
            block.put(sound.samples, offset, count)
            offset += count
            if (!block.hasRemaining()) send()
        }
        return null
    }

    private fun send() {
        val samples = Base64.getEncoder().encodeToString(block.array())
        blocks.sendObject(mapOf("elapsedRealtimeNanos" to now(), "samples" to samples))
        block.clear()
    }

    override fun onEnd(state: String) {
        block.clear()
        history()?.clear()
        if (state != "stopped") onInterrupted(this)
    }
}
