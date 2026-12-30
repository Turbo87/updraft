package aero.updraft.mobile

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Test

class SoundHistoryTest {
    private object SilentInput : MicrophoneInput {
        override val audioSource = 9
        override fun read(samples: ByteArray) = 0
        override fun problem(): String? = null
        override fun time(): FrameTime? = null
        override fun close() = Unit
    }

    private val history = SoundHistory(maxBytes = 12)
    private val sound = Sound(SilentInput)

    /** Adds a block of two frames that starts at [firstFrame]. */
    private fun append(firstFrame: Long, value: Int) {
        sound.firstFrame = firstFrame
        sound.size = 4
        sound.samples.fill(value.toByte())
        history.append(sound)
    }

    private fun valuesBefore(frame: Long) = history.before(frame).map { block ->
        assertEquals(4, block.size)
        block.first().toInt()
    }

    @Test
    fun `keeps only the newest sound`() {
        repeat(5) { append(firstFrame = it * 2L, value = it) }

        assertEquals(listOf(2, 3, 4), valuesBefore(10))
    }

    @Test
    fun `excludes the block that a new recording gets itself`() {
        repeat(3) { append(firstFrame = it * 2L, value = it) }

        assertEquals(listOf(0, 1), valuesBefore(4))
    }

    @Test
    fun `gives nothing if sound is missing before the recording`() {
        append(firstFrame = 0, value = 1)

        assertEquals(emptyList<Int>(), valuesBefore(4))
    }

    @Test
    fun `starts again after missing sound`() {
        append(firstFrame = 0, value = 1)
        append(firstFrame = 8, value = 2)

        assertEquals(listOf(2), valuesBefore(10))
    }

    @Test
    fun `starts again with a new microphone`() {
        append(firstFrame = 100, value = 1)
        history.clear()
        append(firstFrame = 0, value = 2)

        assertEquals(listOf(2), valuesBefore(2))
    }

    @Test
    fun `a queue writes one large part for each new block until it has little sound left`() {
        val blocks = List(20) { index -> ByteArray(4_096) { index.toByte() } }
        val written = mutableListOf<ByteArray>()
        val queue = SoundQueue(blocks.take(17), written::add)

        val live = ByteArray(5_000)
        for (block in blocks.drop(17)) {
            block.copyInto(live)
            queue.add(live, block.size)
        }

        assertEquals(listOf(32_768, 32_768), written.map { it.size })
        assertEquals(16_384, queue.bytes)
        queue.flush(deadline = Long.MAX_VALUE)
        assertEquals(0, queue.bytes)
        assertArrayEquals(join(blocks), join(written))
    }

    @Test
    fun `a flush stops at its deadline`() {
        val written = mutableListOf<ByteArray>()
        val queue = SoundQueue(listOf(ByteArray(4)), written::add)

        queue.flush(deadline = System.nanoTime())

        assertEquals(emptyList<ByteArray>(), written)
    }

    private fun join(blocks: List<ByteArray>) = blocks.fold(byteArrayOf()) { sum, block -> sum + block }
}
