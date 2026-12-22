package aero.updraft.mobile

import app.tauri.plugin.JSObject

/**
 * The state of the internal GPS after a session start.
 *
 * `InternalGpsStatus` in `libs/tauri_plugin_updraft/src/models.rs` reads the
 * JSON form. A change of the fields must include both files.
 */
internal sealed class InternalGpsStatus {
    object Running : InternalGpsStatus()

    /** The pilot did not allow precise location. */
    object PermissionDenied : InternalGpsStatus()

    /**
     * Location is off for the whole device. The receiver started, and its fixes
     * arrive when the pilot turns location on. Only [currentInternalGps]
     * returns this state.
     */
    object LocationOff : InternalGpsStatus()

    /** Android could not start the receiver, for example because the device has none. */
    data class Unavailable(val reason: String) : InternalGpsStatus()
}

/** Calls [start], which returns the reason for a failure, only if [location] is allowed. */
internal fun startInternalGps(location: Boolean, start: () -> Exception?): InternalGpsStatus {
    if (!location) return InternalGpsStatus.PermissionDenied
    val failure = start() ?: return InternalGpsStatus.Running
    return InternalGpsStatus.Unavailable(failure.toString())
}

/**
 * Returns whether a return to the app must start the session again.
 *
 * [gps] is the state after the last start, or null if no session runs.
 */
internal fun needsSessionStart(gps: InternalGpsStatus?, location: Boolean): Boolean = when (gps) {
    null, is InternalGpsStatus.Unavailable -> true
    InternalGpsStatus.PermissionDenied -> location
    InternalGpsStatus.Running, InternalGpsStatus.LocationOff -> false
}

/**
 * Returns the state for the pilot, or null if it is not known.
 *
 * [lastStart] can be older than the permission. After the pilot allows
 * location, the state is not known until the next start ends. The page
 * therefore does not show a problem that the pilot already solved.
 *
 * [gpsEnabled] is false while location is off for the whole device. It is also
 * false without a receiver, so only a receiver that started can report
 * [InternalGpsStatus.LocationOff].
 */
internal fun currentInternalGps(
    lastStart: InternalGpsStatus?,
    location: Boolean,
    gpsEnabled: Boolean
): InternalGpsStatus? = when {
    !location -> InternalGpsStatus.PermissionDenied
    lastStart == InternalGpsStatus.PermissionDenied -> null
    lastStart == InternalGpsStatus.Running && !gpsEnabled -> InternalGpsStatus.LocationOff
    else -> lastStart
}

internal fun InternalGpsStatus.toJsObject(): JSObject = when (this) {
    InternalGpsStatus.Running -> JSObject().put("status", "running")
    InternalGpsStatus.PermissionDenied -> JSObject().put("status", "permissionDenied")
    InternalGpsStatus.LocationOff -> JSObject().put("status", "locationOff")
    is InternalGpsStatus.Unavailable -> JSObject()
        .put("status", "unavailable")
        .put("reason", reason)
}
