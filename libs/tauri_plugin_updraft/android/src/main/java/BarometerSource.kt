package aero.updraft.mobile

import android.content.Context
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import android.os.Handler
import android.os.HandlerThread
import android.os.SystemClock
import app.tauri.plugin.Channel
import app.tauri.plugin.JSObject
import org.json.JSONArray

/**
 * Sends the samples of the internal barometer in batches on a channel.
 *
 * A batch is a JSON object with these fields:
 *
 * - `receivedAtNanos`: `System.nanoTime()` when the batch is sent. Rust reads
 *   the same clock, `CLOCK_MONOTONIC`, for debug recording timestamps.
 * - `elapsedRealtimeNanos`: `SystemClock.elapsedRealtimeNanos()` at the same
 *   time. This clock also counts deep sleep.
 * - `samples`: the samples in the order of arrival. Each sample has the
 *   `timestampNanos` of its `SensorEvent`, on the clock of
 *   `elapsedRealtimeNanos`, and the pressure in `hectopascals`.
 *
 * A batch holds the samples of [BATCH_INTERVAL_MILLIS]. A batch for each
 * sample would cost one channel message for each sample. Rust uses the two
 * clock values to find the time of each sample on the clock of
 * `receivedAtNanos`.
 */
internal class BarometerSource(context: Context, private val samples: Channel) :
    SensorEventListener {
    private val manager = context.getSystemService(SensorManager::class.java)
    private val thread = HandlerThread("updraft-barometer")
    private var handler: Handler? = null
    private val batch = SampleBatch()
    private val flush = Runnable { flush() }

    /** Throws an exception if the device has no barometer or Android refuses the listener. */
    fun start() {
        val sensor = manager?.getDefaultSensor(Sensor.TYPE_PRESSURE)
            ?: throw IllegalStateException("the device has no barometer")
        thread.start()
        val handler = Handler(thread.looper)
        if (!manager.registerListener(this, sensor, SAMPLING_PERIOD_MICROS, handler)) {
            thread.quit()
            throw IllegalStateException("Android refused the barometer listener")
        }
        this.handler = handler
        handler.postDelayed(flush, BATCH_INTERVAL_MILLIS)
    }

    /** Stops the barometer. The batch that is not sent yet is lost. */
    fun stop() {
        manager?.unregisterListener(this)
        thread.quit()
    }

    override fun onSensorChanged(event: SensorEvent) {
        batch.add(event.timestamp, event.values[0])
    }

    override fun onAccuracyChanged(sensor: Sensor, accuracy: Int) {
    }

    private fun flush() {
        batch.take()?.let { taken ->
            val array = JSONArray()
            for (sample in taken) {
                array.put(
                    JSObject()
                        .put("timestampNanos", sample.timestampNanos)
                        // A boxed `Float` keeps its short decimal form in the
                        // JSON. A `Double` would add the digits of the
                        // conversion.
                        .put("hectopascals", sample.hectopascals as Any)
                )
            }
            samples.send(
                JSObject()
                    .put("receivedAtNanos", System.nanoTime())
                    .put("elapsedRealtimeNanos", SystemClock.elapsedRealtimeNanos())
                    .put("samples", array)
            )
        }
        handler?.postDelayed(flush, BATCH_INTERVAL_MILLIS)
    }

    private companion object {
        /** 50 Hz. Most barometers deliver less often. */
        const val SAMPLING_PERIOD_MICROS = 20_000
        const val BATCH_INTERVAL_MILLIS = 200L
    }
}

/** One sample of the barometer. */
internal data class BarometerSample(val timestampNanos: Long, val hectopascals: Float)

/** Collects samples until the next batch is sent. */
internal class SampleBatch {
    private var samples = ArrayList<BarometerSample>()

    fun add(timestampNanos: Long, hectopascals: Float) {
        samples.add(BarometerSample(timestampNanos, hectopascals))
    }

    /** Returns the collected samples and starts a new batch, or `null` if there are none. */
    fun take(): List<BarometerSample>? {
        if (samples.isEmpty()) return null
        val taken = samples
        samples = ArrayList()
        return taken
    }
}
