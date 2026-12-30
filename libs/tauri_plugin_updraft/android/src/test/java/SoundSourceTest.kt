package aero.updraft.mobile

import app.tauri.plugin.Channel
import com.fasterxml.jackson.databind.JsonNode
import com.fasterxml.jackson.databind.ObjectMapper
import java.util.Base64
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class SoundSourceTest {
    private object SilentInput : MicrophoneInput {
        override val audioSource = 9
        override fun read(samples: ByteArray) = 0
        override fun problem(): String? = null
        override fun time(): FrameTime? = null
        override fun close() = Unit
    }

    private val sent = mutableListOf<JsonNode>()
    private val interrupted = mutableListOf<SoundSource>()
    private val mapper = ObjectMapper()
    private val channel = Channel(1, { sent.add(mapper.readTree(it)) }, mapper)
    private var now = 0L
    private var history: SoundHistory? = null
    private val source = SoundSource(channel, { now }, { history }, { interrupted += it })

    /** Sends sound in blocks of 4096 bytes and returns the bytes. */
    private fun sendSound(blocks: Int, problem: String? = null): ByteArray {
        val sound = Sound(SilentInput)
        sound.problem = problem
        var bytes = byteArrayOf()
        repeat(blocks) {
            sound.samples.fill((it + 1).toByte())
            sound.size = sound.samples.size
            now += 1
            assertNull(source.onSound(sound))
            bytes += sound.samples
        }
        return bytes
    }

    @Test
    fun `sends each quarter of a second with the time of its end`() {
        val bytes = sendSound(12)

        assertEquals(listOf(6L, 12L), sent.map { it["elapsedRealtimeNanos"].asLong() })
        val samples = sent.map { Base64.getDecoder().decode(it["samples"].asText()) }
        assertArrayEquals(bytes.copyOfRange(0, 24_000), samples[0])
        assertArrayEquals(bytes.copyOfRange(24_000, 48_000), samples[1])
    }

    @Test
    fun `continues while Android withholds the sound`() {
        sendSound(6, problem = "gap")

        assertEquals(1, sent.size)
    }

    @Test
    fun `starts a new block after an interruption`() {
        sendSound(5)
        source.onEnd("gap")
        assertEquals(listOf(source), interrupted)

        val bytes = sendSound(6)

        val samples = Base64.getDecoder().decode(sent.single()["samples"].asText())
        assertArrayEquals(bytes.copyOfRange(0, 24_000), samples)
    }

    @Test
    fun `keeps the sound only until the microphone ends`() {
        val history = SoundHistory().also { history = it }
        val bytes = sendSound(1)
        assertArrayEquals(bytes, history.before(2_048).single())

        source.onEnd("gap")

        assertEquals(emptyList<ByteArray>(), history.before(2_048))
    }

    @Test
    fun `a requested end is no interruption`() {
        source.onEnd("stopped")

        assertEquals(emptyList<SoundSource>(), interrupted)
    }
}
