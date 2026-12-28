package aero.updraft.mobile

import java.util.concurrent.CountDownLatch
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test

class MicrophoneTest {
    private val inputs = LinkedBlockingQueue<TestInput>()

    private open class TestInput : MicrophoneInput {
        override val audioSource = 9
        val closed = CountDownLatch(1)
        @Volatile var problem: String? = null

        override fun read(samples: ByteArray) = 4
        override fun problem() = problem
        override fun time(): FrameTime? = null
        override fun close() = closed.countDown()
    }

    private class TestListener(private val end: (frame: Long) -> String? = { null }) : MicrophoneListener {
        val frames = LinkedBlockingQueue<Long>()
        val ends = LinkedBlockingQueue<String>()

        override fun onSound(sound: Sound): String? {
            if (frames.size < 100) frames += sound.firstFrame
            return end(sound.firstFrame)
        }

        override fun onEnd(state: String) {
            ends += state
        }

        fun awaitSound(): Long = checkNotNull(frames.poll(5, TimeUnit.SECONDS))
        fun awaitEnd(): String? = ends.poll(5, TimeUnit.SECONDS)
    }

    private fun microphone(input: () -> TestInput = { TestInput() }) = Microphone { input().also { inputs += it } }

    @Test
    fun `listeners share one microphone until the last one leaves`() {
        val microphone = microphone()
        val first = TestListener()
        val second = TestListener()

        microphone.add(first)
        assertEquals(0L, first.awaitSound())
        assertEquals(2L, first.awaitSound())
        microphone.add(second)
        assertTrue(second.awaitSound() > 0)

        microphone.stop(first)
        assertEquals("stopped", first.awaitEnd())
        second.frames.clear()
        second.awaitSound()

        microphone.stop(second)
        assertEquals("stopped", second.awaitEnd())
        val input = inputs.remove()
        assertTrue(input.closed.await(5, TimeUnit.SECONDS))
        assertTrue(inputs.isEmpty())
        assertTrue(first.ends.isEmpty())
    }

    @Test
    fun `a listener can end alone`() {
        val microphone = microphone()
        val full = TestListener { frame -> "budget".takeIf { frame >= 4 } }
        val other = TestListener()
        microphone.add(other)
        other.awaitSound()

        microphone.add(full)

        assertEquals("budget", full.awaitEnd())
        other.frames.clear()
        other.awaitSound()
        assertTrue(other.ends.isEmpty())
        microphone.stop(other)
        assertEquals("stopped", other.awaitEnd())
    }

    @Test
    fun `a problem ends all listeners and a new listener opens the microphone again`() {
        val microphone = microphone()
        val listeners = List(2) { TestListener() }
        listeners.forEach(microphone::add)
        listeners.forEach { it.awaitSound() }

        inputs.remove().problem = "permission"

        assertEquals(listOf("permission", "permission"), listeners.map { it.awaitEnd() })
        val next = TestListener()
        microphone.add(next)
        assertEquals(0L, next.awaitSound())
        assertNotNull(inputs.poll())
        microphone.stop(next)
        assertEquals("stopped", next.awaitEnd())
    }

    @Test
    fun `a refused microphone ends its listener`() {
        val microphone = Microphone { throw SecurityException() }
        val listener = TestListener()

        microphone.add(listener)

        assertEquals("permission", listener.awaitEnd())
    }

    @Test
    fun `a listener can stop while the microphone delivers no sound`() {
        val listener = TestListener()
        lateinit var microphone: Microphone
        microphone = microphone {
            object : TestInput() {
                override fun read(samples: ByteArray): Int {
                    microphone.stop(listener)
                    return 0
                }
            }
        }

        microphone.add(listener)

        assertEquals("stopped", listener.awaitEnd())
    }

    @Test
    fun `an interruption leaves a gap`() {
        val microphone = microphone()
        val listener = TestListener()
        assertFalse(microphone.isRunning)
        microphone.add(listener)
        listener.awaitSound()
        assertTrue(microphone.isRunning)

        microphone.interrupt()

        assertEquals("gap", listener.awaitEnd())
    }
}
