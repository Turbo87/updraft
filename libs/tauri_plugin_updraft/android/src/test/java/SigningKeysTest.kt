package aero.updraft.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit

class SigningKeysTest {
    private val results = LinkedBlockingQueue<Result<Any?>>()

    private fun next(): Result<Any?> =
        checkNotNull(results.poll(5, TimeUnit.SECONDS)) { "The task should have a result" }

    @Test
    fun `the thread reports a failure and continues with the next task`() {
        val thread = KeystoreThread()
        val failure = IllegalStateException("no key")

        thread.run({ throw failure }, results::add)
        thread.run({ Thread.currentThread() }, results::add)

        assertEquals(failure, next().exceptionOrNull())
        assertNotEquals(Thread.currentThread(), next().getOrThrow())
    }

    @Test
    fun `a failure shows all causes`() {
        val cause = IllegalStateException("out of keys")
        val error = RuntimeException("failed to generate the key", cause)

        val expected = "java.lang.RuntimeException: failed to generate the key: " +
            "java.lang.IllegalStateException: out of keys"
        assertEquals(expected, error.describe())
    }
}
