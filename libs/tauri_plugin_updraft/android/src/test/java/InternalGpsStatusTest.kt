package aero.updraft.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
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

    @Test
    fun `reports the last start while location access is unchanged`() {
        val unavailable = InternalGpsStatus.Unavailable("provider doesn't exist: gps")

        for (lastStart in listOf(InternalGpsStatus.Running, unavailable)) {
            assertEquals(
                lastStart,
                currentInternalGps(lastStart, location = true, gpsEnabled = true)
            )
        }
    }

    @Test
    fun `reports that location is off while the receiver runs`() {
        assertEquals(
            InternalGpsStatus.LocationOff,
            currentInternalGps(InternalGpsStatus.Running, location = true, gpsEnabled = false)
        )
    }

    @Test
    fun `reports a missing receiver and not that its provider is off`() {
        val unavailable = InternalGpsStatus.Unavailable("provider doesn't exist: gps")

        assertEquals(
            unavailable,
            currentInternalGps(unavailable, location = true, gpsEnabled = false)
        )
    }

    @Test
    fun `reports missing location access before the first start`() {
        assertEquals(
            InternalGpsStatus.PermissionDenied,
            currentInternalGps(lastStart = null, location = false, gpsEnabled = false)
        )
    }

    @Test
    fun `reports no state between a location grant and the next start`() {
        assertNull(
            currentInternalGps(
                InternalGpsStatus.PermissionDenied,
                location = true,
                gpsEnabled = true
            )
        )
    }
}
