package aero.updraft.mobile

import org.junit.Assert.assertEquals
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
}
