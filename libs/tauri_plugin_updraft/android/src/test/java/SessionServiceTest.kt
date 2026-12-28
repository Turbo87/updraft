package aero.updraft.mobile

import android.app.Service
import android.content.pm.ServiceInfo
import android.os.Build
import app.tauri.plugin.Channel
import com.fasterxml.jackson.databind.ObjectMapper
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SessionServiceTest {
    @Test
    fun `SPP action selects only its carried connection ID`() {
        assertEquals(
            73L,
            sppAttemptConnectionId(
                action = ACTION_SPP_ATTEMPT,
                hasConnectionId = true,
                connectionId = 73
            )
        )
        assertNull(
            sppAttemptConnectionId(
                action = ACTION_SPP_ATTEMPT,
                hasConnectionId = false,
                connectionId = 0
            )
        )
        assertNull(
            sppAttemptConnectionId(
                action = "aero.updraft.mobile.UNKNOWN",
                hasConnectionId = true,
                connectionId = 73
            )
        )
    }

    @Test
    fun `only the quit action requests a quit`() {
        assertTrue(isQuitRequest(ACTION_QUIT))
        assertFalse(isQuitRequest(ACTION_SPP_ATTEMPT))
        assertFalse(isQuitRequest(null))
    }

    @Test
    fun `quits at once without a quit request channel`() {
        var quits = 0
        val fallbacks = mutableListOf<() -> Unit>()

        requestQuit(quitRequests = null, quit = { quits++ }, scheduleFallback = { fallbacks += it })

        assertEquals(1, quits)
        assertTrue(fallbacks.isEmpty())
    }

    @Test
    fun `notification quit waits for the microphone before closing the debug recording`() {
        val sent = mutableListOf<String>()
        val quitRequests = Channel(1, { sent += it }, ObjectMapper())
        var quits = 0
        val fallbacks = mutableListOf<() -> Unit>()
        lateinit var audioStopped: () -> Unit

        requestQuit(quitRequests, quit = { quits++ }, stopAudio = { audioStopped = it }) {
            fallbacks += it
        }

        assertTrue(sent.isEmpty())
        assertEquals(0, quits)
        assertEquals(1, fallbacks.size)
        audioStopped()
        assertEquals(listOf("{}"), sent)

        fallbacks.single()()

        assertEquals(1, quits)
    }

    @Test
    fun `ends with the app task only before the first session start`() {
        val fixes = Channel(1, {}, ObjectMapper())

        assertTrue(endsWithTask(isForeground = true, fixes = null))
        assertFalse(endsWithTask(isForeground = true, fixes))
    }

    @Test
    fun `a task removal from before a process death does not end the new process`() {
        assertFalse(endsWithTask(isForeground = false, fixes = null))
    }

    @Test
    fun `uses connected device foreground type without location access`() {
        assertEquals(
            ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE,
            foregroundServiceTypes(location = false)
        )
    }

    @Test
    fun `adds location foreground type with location access`() {
        assertEquals(
            ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION or
                ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE,
            foregroundServiceTypes(location = true)
        )
    }

    @Test
    fun `starts after every permission prompt and source denial`() {
        val deniedSources = SourcePermissions(location = false, spp = false)

        assertEquals(
            StartupAction.RequestLocation,
            startupAction(StartupStage.Location, deniedSources, notificationsGranted = false, Build.VERSION_CODES.TIRAMISU)
        )
        assertEquals(
            StartupAction.RequestNearbyDevices,
            startupAction(
                StartupStage.NearbyDevices,
                deniedSources,
                notificationsGranted = false,
                Build.VERSION_CODES.TIRAMISU
            )
        )
        assertEquals(
            StartupAction.RequestNotifications,
            startupAction(
                StartupStage.Notifications,
                deniedSources,
                notificationsGranted = false,
                Build.VERSION_CODES.TIRAMISU
            )
        )
        assertEquals(
            StartupAction.StartService(deniedSources),
            startupAction(
                StartupStage.Notifications,
                deniedSources,
                notificationsGranted = true,
                Build.VERSION_CODES.TIRAMISU
            )
        )
    }

    @Test
    fun `asks for the microphone only when the engine noise measurement needs it`() {
        val sources = SourcePermissions(location = true, spp = true)
        val action = { stage: StartupStage, needsMicrophone: Boolean ->
            startupAction(stage, sources, false, Build.VERSION_CODES.TIRAMISU, needsMicrophone)
        }

        for (stage in listOf(StartupStage.Location, StartupStage.NearbyDevices, StartupStage.Microphone)) {
            assertEquals(StartupAction.RequestMicrophone, action(stage, true))
            assertEquals(StartupAction.RequestNotifications, action(stage, false))
        }
        assertEquals(StartupAction.RequestNotifications, action(StartupStage.Notifications, true))
    }

    @Test
    fun `starts the permitted source combinations after optional notifications`() {
        assertEquals(
            StartupAction.StartService(SourcePermissions(location = true, spp = false)),
            startupAction(
                StartupStage.Notifications,
                SourcePermissions(location = true, spp = false),
                notificationsGranted = true,
                Build.VERSION_CODES.TIRAMISU
            )
        )
        assertEquals(
            StartupAction.StartService(SourcePermissions(location = false, spp = true)),
            startupAction(
                StartupStage.Notifications,
                SourcePermissions(location = false, spp = true),
                notificationsGranted = false,
                Build.VERSION_CODES.S
            )
        )
        assertEquals(
            StartupAction.StartService(SourcePermissions(location = true, spp = true)),
            startupAction(
                StartupStage.Notifications,
                SourcePermissions(location = true, spp = true),
                notificationsGranted = true,
                Build.VERSION_CODES.TIRAMISU
            )
        )
    }

    @Test
    fun `treats Nearby Devices as granted before Android S`() {
        val sources = sourcePermissions(
            locationGranted = false,
            nearbyDevicesGranted = false,
            sdkInt = Build.VERSION_CODES.S - 1
        )

        assertEquals(SourcePermissions(location = false, spp = true), sources)
        assertEquals(
            StartupAction.StartService(sources),
            startupAction(
                StartupStage.Notifications,
                sources,
                notificationsGranted = true,
                Build.VERSION_CODES.S - 1
            )
        )
    }

    @Test
    fun `finishes after notification denial without requesting it again`() {
        val locationOnly = SourcePermissions(location = true, spp = false)

        assertEquals(
            StartupAction.StartService(locationOnly),
            startupAction(
                StartupStage.Finalize,
                locationOnly,
                notificationsGranted = false,
                Build.VERSION_CODES.TIRAMISU
            )
        )
    }

    @Test
    fun `retains foreground types across starts and resets on destruction`() {
        val state = ForegroundServiceTypeState()
        val all = ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION or
            ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE

        state.markForeground(state.requested(location = true))

        assertEquals(all, state.requested(location = false))

        state.reset()

        assertEquals(
            ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE,
            state.requested(location = false)
        )
        assertFalse(state.isForeground)
    }

    @Test
    fun `a microphone start keeps the types of the running session`() {
        val state = ForegroundServiceTypeState()
        val session = state.requested(location = true)
        state.markForeground(session)

        val types = state.requested(location = false, microphone = true)

        assertEquals(session or ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE, types)
    }

    @Test
    fun `refused location type does not affect later SPP starts`() {
        val state = ForegroundServiceTypeState()
        state.markForeground(state.requested(location = false))

        state.requested(location = true)

        assertEquals(
            ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE,
            state.requested(location = false)
        )
    }

    @Test
    fun `failed start stops a service that is not in the foreground`() {
        val state = ForegroundServiceTypeState()

        state.requested(location = true)

        val failure = state.failedStart()
        assertEquals(FailedServiceStart.Stop, failure)
        assertEquals(Service.START_NOT_STICKY, failure.startMode)
    }

    @Test
    fun `existing foreground session survives a failed start`() {
        val state = ForegroundServiceTypeState()
        state.markForeground(state.requested(location = false))

        state.requested(location = true)

        val failure = state.failedStart()
        assertEquals(FailedServiceStart.Keep, failure)
        assertEquals(Service.START_STICKY, failure.startMode)
    }
}
