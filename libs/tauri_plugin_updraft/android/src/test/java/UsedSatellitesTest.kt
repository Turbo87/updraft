package aero.updraft.mobile

import android.location.GnssStatus
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class UsedSatellitesTest {
    private val gps12 = Satellite("gps", 12)
    private val beidou12 = Satellite("beidou", 12)

    @Test
    fun `lists a satellite with two signals once`() {
        val satellites = UsedSatellites()
        satellites.update(listOf(gps12, beidou12, gps12), atNanos = SECOND)

        assertEquals(setOf(gps12, beidou12), satellites.at(SECOND))
    }

    @Test
    fun `knows no satellites before the first status`() {
        assertNull(UsedSatellites().at(SECOND))
    }

    @Test
    fun `keeps a status without used satellites apart from a missing status`() {
        val satellites = UsedSatellites()
        satellites.update(emptyList(), atNanos = SECOND)

        assertEquals(emptySet<Satellite>(), satellites.at(SECOND))
    }

    @Test
    fun `uses the latest status`() {
        val satellites = UsedSatellites()
        satellites.update(listOf(gps12), atNanos = SECOND)
        satellites.update(listOf(beidou12), atNanos = 2 * SECOND)

        assertEquals(setOf(beidou12), satellites.at(2 * SECOND))
    }

    @Test
    fun `uses a status that is newer than the fix`() {
        val satellites = UsedSatellites()
        satellites.update(listOf(gps12), atNanos = 2 * SECOND)

        assertEquals(setOf(gps12), satellites.at(SECOND))
    }

    @Test
    fun `drops a status that is more than 3 seconds older than the fix`() {
        val satellites = UsedSatellites()
        satellites.update(listOf(gps12), atNanos = SECOND)

        assertEquals(setOf(gps12), satellites.at(4 * SECOND))
        assertNull(satellites.at(4 * SECOND + 1))
    }

    @Test
    fun `names each constellation`() {
        val names = (GnssStatus.CONSTELLATION_UNKNOWN..GnssStatus.CONSTELLATION_IRNSS + 1)
            .map(::constellationName)

        assertEquals(
            listOf(
                "unknown", "gps", "sbas", "glonass", "qzss", "beidou", "galileo", "irnss",
                // A constellation that a later Android version adds.
                "unknown"
            ),
            names
        )
    }

    private companion object {
        const val SECOND = 1_000_000_000L
    }
}
