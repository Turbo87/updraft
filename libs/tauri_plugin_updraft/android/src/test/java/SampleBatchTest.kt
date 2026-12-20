package aero.updraft.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class SampleBatchTest {
    @Test
    fun `returns the samples in the order of arrival`() {
        val batch = SampleBatch()
        batch.add(2_000, 1013.25f)
        batch.add(1_000, 1013.5f)

        assertEquals(
            listOf(BarometerSample(2_000, 1013.25f), BarometerSample(1_000, 1013.5f)),
            batch.take()
        )
    }

    @Test
    fun `starts a new batch after each take`() {
        val batch = SampleBatch()
        batch.add(1_000, 1013.25f)
        batch.take()
        batch.add(2_000, 1012.0f)

        assertEquals(listOf(BarometerSample(2_000, 1012.0f)), batch.take())
    }

    @Test
    fun `returns nothing without samples`() {
        assertNull(SampleBatch().take())
    }
}
