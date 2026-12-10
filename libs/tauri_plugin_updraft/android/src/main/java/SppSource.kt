package aero.updraft.mobile

import android.Manifest
import android.annotation.SuppressLint
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothSocket
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.util.Base64
import androidx.core.content.ContextCompat
import app.tauri.plugin.Channel
import java.util.UUID

internal class SppSource(
    private val serviceUuid: String,
    private val events: Channel,
    private val readerFactory: (
        serviceUuid: String,
        onConnected: () -> Unit,
        onBytes: (bytes: ByteArray, receivedAtNanos: Long) -> Unit
    ) -> SppReader,
    private val encoder: (ByteArray) -> String
) : SppAttempt {
    constructor(context: Context, address: String, serviceUuid: String, events: Channel) : this(
        serviceUuid,
        events,
        { selectedServiceUuid, onConnected, onBytes ->
            SppReader(
                createSocket(context, address, selectedServiceUuid),
                onConnected,
                onBytes
            )
        },
        { bytes -> Base64.encodeToString(bytes, Base64.NO_WRAP) }
    )

    private val lock = Any()
    private var stopped = false
    private var reader: SppReader? = null
    private var terminal = false

    override fun run() {
        var failure: Exception? = null
        try {
            val assigned = readerFactory(
                serviceUuid,
                { send(mapOf("type" to "connected")) },
                { bytes, receivedAtNanos ->
                    send(
                        mapOf(
                            "type" to "bytes",
                            "data" to encoder(bytes),
                            "receivedAtNanos" to receivedAtNanos
                        )
                    )
                }
            )
            val stopOnAssignment = synchronized(lock) {
                reader = assigned
                stopped
            }
            failure = if (stopOnAssignment) assigned.stop() else assigned.run()
        } catch (e: Exception) {
            failure = e
        } finally {
            sendTerminal(failure)
        }
    }

    override fun stop(): Exception? {
        val assigned = synchronized(lock) {
            stopped = true
            reader
        }
        return assigned?.stop()
    }

    private fun send(event: Map<String, Any>) {
        synchronized(lock) {
            if (!terminal) {
                events.sendObject(event)
            }
        }
    }

    private fun sendTerminal(failure: Exception?) {
        synchronized(lock) {
            if (!terminal) {
                terminal = true
                events.sendObject(
                    mapOf(
                        "type" to "disconnected",
                        "error" to failure?.toString()
                    )
                )
            }
        }
    }

    companion object {
        @SuppressLint("MissingPermission")
        private fun createSocket(context: Context, address: String, serviceUuid: String): SppSocket {
            if (
                Build.VERSION.SDK_INT >= Build.VERSION_CODES.S &&
                ContextCompat.checkSelfPermission(
                    context,
                    Manifest.permission.BLUETOOTH_CONNECT
                ) != PackageManager.PERMISSION_GRANTED
            ) {
                throw SecurityException("Nearby Devices permission is not granted")
            }

            val manager = context.getSystemService(BluetoothManager::class.java)
                ?: throw IllegalStateException("Bluetooth is unavailable")
            val adapter = manager.adapter
                ?: throw IllegalStateException("Bluetooth is unavailable")
            check(adapter.isEnabled) { "Bluetooth is disabled" }

            val device = adapter.getRemoteDevice(address)
            check(device.bondState == BluetoothDevice.BOND_BONDED) {
                "Bluetooth device $address is not bonded"
            }
            return AndroidSppSocket(
                device.createRfcommSocketToServiceRecord(UUID.fromString(serviceUuid))
            )
        }
    }
}

private class AndroidSppSocket(private val socket: BluetoothSocket) : SppSocket {
    override val input
        get() = socket.inputStream

    override fun connect() {
        socket.connect()
    }

    override fun close() {
        socket.close()
    }
}
