package aero.updraft.mobile

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkCapabilities.NET_CAPABILITY_INTERNET
import android.net.NetworkCapabilities.NET_CAPABILITY_NOT_SUSPENDED
import android.net.NetworkCapabilities.NET_CAPABILITY_VALIDATED
import android.os.Build
import app.tauri.plugin.Channel
import app.tauri.plugin.JSObject

/**
 * Reports the default network of the app on a channel.
 *
 * The reports contain the fields of `DefaultNetwork` in
 * `libs/tauri_plugin_updraft/src/models.rs`. A change of the fields must include both files.
 */
internal class NetworkSource(
    context: Context,
    private val reports: Channel
) : ConnectivityManager.NetworkCallback() {
    private val manager = context.getSystemService(ConnectivityManager::class.java)
    private var capabilities: NetworkCapabilities? = null
    private var blocked: Boolean? = null

    /** Throws an exception if Android refuses the callback. */
    fun start() {
        // Android does not call the callback until a network exists. This report must come
        // before the registration, so that it cannot replace the report of a network.
        reportAbsent()
        manager.registerDefaultNetworkCallback(this)
    }

    /**
     * Starts the state of a new default network.
     *
     * Android 8 and later send the capabilities immediately after this call, and Android 10
     * and later also send the blocked status. A report waits for both. Older versions do not
     * always send them.
     */
    override fun onAvailable(network: Network) {
        val sendsCapabilities = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O
        val sendsBlocked = Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q
        capabilities = if (sendsCapabilities) null else manager.getNetworkCapabilities(network)
        blocked = if (sendsBlocked) null else false
        report()
    }

    override fun onCapabilitiesChanged(network: Network, capabilities: NetworkCapabilities) {
        this.capabilities = capabilities
        report()
    }

    override fun onBlockedStatusChanged(network: Network, blocked: Boolean) {
        this.blocked = blocked
        report()
    }

    override fun onLost(network: Network) {
        reportAbsent()
    }

    private fun reportAbsent() {
        reports.send(JSObject().put("status", "absent"))
    }

    private fun report() {
        val capabilities = capabilities ?: return
        val blocked = blocked ?: return
        val suspended = Build.VERSION.SDK_INT >= Build.VERSION_CODES.P &&
            !capabilities.hasCapability(NET_CAPABILITY_NOT_SUSPENDED)

        reports.send(
            JSObject()
                .put("status", "present")
                .put("internet", capabilities.hasCapability(NET_CAPABILITY_INTERNET))
                .put("validated", capabilities.hasCapability(NET_CAPABILITY_VALIDATED))
                .put("suspended", suspended)
                .put("blocked", blocked)
        )
    }
}
