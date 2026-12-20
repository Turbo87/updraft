package aero.updraft.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class InternalGpsStatusTest {
    @Test
    fun `reports a receiver that started`() {
        assertEquals(InternalGpsStatus.Running, startInternalGps(location = true) { null })
    }

    @Test
    fun `reports a receiver that cannot start instead of failing`() {
        val status = startInternalGps(location = true) {
            IllegalArgumentException("provider doesn't exist: gps")
        }

        assertEquals(
            InternalGpsStatus.Unavailable(
                "java.lang.IllegalArgumentException: provider doesn't exist: gps"
            ),
            status
        )
    }

    @Test
    fun `does not start the receiver without location access`() {
        val status = startInternalGps(location = false) {
            throw AssertionError("started without location access")
        }

        assertEquals(InternalGpsStatus.PermissionDenied, status)
    }

    @Test
    fun `starts the session again without a running session`() {
        assertTrue(needsSessionStart(gps = null, location = false))
        assertTrue(needsSessionStart(gps = null, location = true))
    }

    @Test
    fun `starts the session again after the pilot allows location`() {
        assertFalse(needsSessionStart(InternalGpsStatus.PermissionDenied, location = false))
        assertTrue(needsSessionStart(InternalGpsStatus.PermissionDenied, location = true))
    }

    @Test
    fun `tries an unavailable receiver again`() {
        val unavailable = InternalGpsStatus.Unavailable("provider doesn't exist: gps")

        assertTrue(needsSessionStart(unavailable, location = true))
    }

    @Test
    fun `does not start the session again while the receiver runs`() {
        assertFalse(needsSessionStart(InternalGpsStatus.Running, location = true))
    }
}
