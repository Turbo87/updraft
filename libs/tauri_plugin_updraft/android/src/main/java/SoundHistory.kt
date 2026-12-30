package aero.updraft.mobile

import java.io.ByteArrayOutputStream

/** One minute of sound in bytes. */
private const val MINUTE_SIZE = 60 * SAMPLE_RATE * 2

/**
 * The smallest size of a write in bytes, about 0.3 s of sound.
 *
 * The microphone delivers about 0.02 s in one block. The Android encoder needs almost the same time for
 * a small and for a large write, so it could not catch up with such small ones.
 */
private const val WRITE_SIZE = 32_768

/**
 * Keeps the latest sound of the microphone in memory, so that a recording can start before its
 * trigger. The oldest sound goes first when there are more than [maxBytes].
 *
 * Only the microphone thread uses the sound.
 */
internal class SoundHistory(private val maxBytes: Int = MINUTE_SIZE) {
    private val blocks = ArrayDeque<ByteArray>()
    private var bytes = 0

    /** The number of frames that the microphone delivered up to the end of [blocks]. */
    private var endFrame = 0L

    /** Adds a block. Missing sound before the block removes all earlier blocks. */
    fun append(sound: Sound) {
        if (sound.firstFrame != endFrame) clear()
        blocks += sound.samples.copyOf(sound.size)
        bytes += sound.size
        endFrame = sound.firstFrame + sound.size / 2
        while (bytes > maxBytes) bytes -= blocks.removeFirst().size
    }

    /**
     * Returns the blocks that end at [frame] without a gap, oldest first.
     *
     * The history can already contain the block that starts at [frame].
     */
    fun before(frame: Long): List<ByteArray> {
        var end = endFrame
        var count = blocks.size
        while (count > 0 && end > frame) end -= blocks[--count].size / 2
        return if (end == frame) blocks.take(count) else emptyList()
    }

    fun clear() {
        blocks.clear()
        bytes = 0
    }
}

/**
 * Passes sound to [write] in order and in large parts, starting with the [earlier] blocks.
 *
 * Each call of [add] writes at most one part. Writing all earlier blocks at once would block the
 * microphone thread, and the microphone would lose sound.
 */
internal class SoundQueue(earlier: List<ByteArray>, private val write: (samples: ByteArray) -> Unit) {
    private val blocks = ArrayDeque(earlier)

    /** The size of the sound that is not written yet. */
    var bytes = earlier.sumOf { it.size }
        private set

    /** Adds the newest sound. The caller can use the memory of [samples] again. */
    fun add(samples: ByteArray, size: Int) {
        blocks += samples.copyOf(size)
        bytes += size
        if (bytes >= WRITE_SIZE) writePart()
    }

    /** Writes the rest until [deadline], a time of `System.nanoTime()`. Later sound is lost. */
    fun flush(deadline: Long) {
        while (blocks.isNotEmpty() && System.nanoTime() < deadline) writePart()
    }

    private fun writePart() {
        val part = ByteArrayOutputStream(WRITE_SIZE)
        while (blocks.isNotEmpty() && part.size() < WRITE_SIZE) blocks.removeFirst().let { part.write(it, 0, it.size) }
        bytes -= part.size()
        write(part.toByteArray())
    }
}
