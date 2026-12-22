package aero.updraft.mobile

import android.location.GnssStatus

/**
 * A navigation satellite.
 *
 * `Satellite` in `libs/tauri_plugin_updraft/src/models.rs` reads the JSON form.
 * A change of the fields must include both files.
 *
 * [constellation] is a name from [constellationName]. [number] comes from
 * [GnssStatus.getSvid] and is only unique within the constellation.
 */
internal data class Satellite(val constellation: String, val number: Int)

/**
 * Keeps the used satellites of the latest [GnssStatus] for the next fixes.
 *
 * Android sends the status and the fix in separate callbacks. All times are on
 * the clock of `SystemClock.elapsedRealtimeNanos()`.
 */
internal class UsedSatellites {
    private var latest: Set<Satellite>? = null
    private var updatedAtNanos = 0L

    /**
     * Replaces the satellites with those of a status that arrived at [atNanos].
     *
     * [signals] has one entry for each used signal. A phone with two frequency
     * bands can use two signals of one satellite.
     */
    fun update(signals: List<Satellite>, atNanos: Long) {
        latest = signals.toSet()
        updatedAtNanos = atNanos
    }

    /**
     * Returns the satellites for a fix with the time [fixNanos].
     *
     * Returns null before the first status, and if the latest status arrived
     * more than [MAX_AGE_NANOS] before the fix.
     */
    fun at(fixNanos: Long): Set<Satellite>? =
        latest.takeIf { fixNanos - updatedAtNanos <= MAX_AGE_NANOS }

    private companion object {
        /** Android sends about one status each second. One or two can be late or missing. */
        const val MAX_AGE_NANOS = 3_000_000_000L
    }
}

/**
 * Returns the name of a constellation from [GnssStatus.getConstellationType].
 *
 * `Constellation` in `libs/tauri_plugin_updraft/src/models.rs` reads the names.
 * A later Android version can add a constellation. It gets the name `unknown`,
 * because Rust rejects a fix with a name that it does not know.
 */
internal fun constellationName(type: Int): String = when (type) {
    GnssStatus.CONSTELLATION_GPS -> "gps"
    GnssStatus.CONSTELLATION_SBAS -> "sbas"
    GnssStatus.CONSTELLATION_GLONASS -> "glonass"
    GnssStatus.CONSTELLATION_QZSS -> "qzss"
    GnssStatus.CONSTELLATION_BEIDOU -> "beidou"
    GnssStatus.CONSTELLATION_GALILEO -> "galileo"
    GnssStatus.CONSTELLATION_IRNSS -> "irnss"
    else -> "unknown"
}
