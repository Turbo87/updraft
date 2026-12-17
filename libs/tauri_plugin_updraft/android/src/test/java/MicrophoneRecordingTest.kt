package aero.updraft.mobile

import java.nio.ByteBuffer
import java.nio.ByteOrder
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class MicrophoneRecordingTest {
    @Test
    fun `the smaller limit applies to pending bytes including the last block`() {
        assertEquals(49_999_900L, remainingAudioBytes(0, 550_000_000, 100))
        assertEquals(0L, remainingAudioBytes(999_999_900, 600_000_000, 100))
        val full = assertThrows(AudioLimit::class.java) {
            remainingAudioBytes(999_999_900, 600_000_000, 101)
        }
        assertEquals("budget", full.reason)
        val externalWrite = assertThrows(AudioLimit::class.java) {
            remainingAudioBytes(0, 500_000_099, 100)
        }
        assertEquals("reserve", externalWrite.reason)
    }

    @Test
    fun `comments follow STREAMINFO and count UTF-8 bytes`() {
        val info = ByteArray(34) { it.toByte() }
        val config = "fLaC".toByteArray() + byteArrayOf(-128, 0, 0, 34) + info
        val tag = "MODEL=Ä"
        val bytes = flacHeader(config, listOf(tag))
        assertArrayEquals(flacHeader(info, listOf(tag)), bytes)
        assertArrayEquals(info, bytes.copyOfRange(8, 42))
        val buffer = ByteBuffer.wrap(bytes)
        assertEquals(34, buffer.getInt(4))
        assertEquals((0x84 shl 24) or (bytes.size - 46), buffer.getInt(42))
        buffer.order(ByteOrder.LITTLE_ENDIAN)
        val count = 50 + buffer.getInt(46)
        assertEquals(1, buffer.getInt(count))
        assertEquals(8, buffer.getInt(count + 4))
        assertEquals(tag, String(bytes, count + 8, 8, Charsets.UTF_8))
    }
}
