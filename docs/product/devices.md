# External Devices

Status: Current behavior

Updraft connects to external instruments through saved device entries. The
core owns the ordered configuration. The Tauri shell owns transport workers and
platform APIs.

## Supported connections

The current model supports two connection types:

- A TCP client connects to a host and port.
- Bluetooth Classic SPP connects to a device address and service UUID.

TCP provides the desktop development path and supports instruments that expose
a TCP server. Android provides Bluetooth SPP. Other desktop platforms retain
saved Bluetooth entries but cannot create a Bluetooth connection.

New Bluetooth entries use the standard SPP UUID. A saved device can retain a
custom UUID. The current frontend does not offer a control to change that UUID.

## Identity and order

The core assigns an `ExternalDeviceId` when it loads or creates an entry. The ID
identifies runtime state during one core session. The stored snapshot contains
the ordered configurations, not the runtime IDs.

Order defines priority for selected flight-data domains. A disconnected or
disabled device keeps its position. Reordering must contain every current ID
exactly once.

Every byte batch and connection-state update includes its device ID. This keeps
decoders, diagnostics, and flight-data candidates separate when connections run
in parallel.

## Lifecycle

Adding a device creates an enabled entry. Enabling a device asks the shell to
open its transport. Disabling or deleting it asks the shell to close the
transport.

Editing replaces the complete connection specification. The core closes the old
transport, clears its runtime decoder and candidates, and opens the replacement
when the entry remains enabled.

The shell owns connection attempts, cancellation, and retry delays. Connection
state reports the current situation to the core. It does not ask the core to
perform a retry. An attempt to connect to a TCP device ends after 5 seconds.

A TCP device can disappear without closing the connection, for example after a power loss.
TCP keepalive finds this. The shell then connects again. A device that is on but sends no
data keeps its connection. Keepalive only checks the network adapter of the device, and not
an instrument behind the adapter.

A closed transport sends no more connection states, because the device can already have a
new connection.

Each successful configuration change publishes the complete ordered
`ExternalDevices` topic and persists the complete settings snapshot. Unknown
IDs and invalid reorder requests are errors. They do not change state.

During a [replay](replay.md), the devices of normal mode stay connected. The pilot cannot
change them. The `ExternalDevices` topic is then empty.

## Connection status

The core derives one status for each enabled device:

| Status          | Condition                                                           |
| --------------- | ------------------------------------------------------------------- |
| Receiving data  | A sentence of a known type arrived in the last 5 seconds            |
| Unreadable data | The device is connected, and only other bytes arrive                |
| No data         | The device is connected, and no bytes arrive                        |
| Not connected   | All other cases, also during the first 5 seconds of a connection    |

A known type is a sentence that the NMEA parser decodes. Other sentences do not count,
because the parser also accepts sentences without a checksum. A connection with a wrong
baud rate therefore produces sentences of unknown types. A sentence without usable values
counts, so that a FLARM without a GPS fix has the status "Receiving data".

A FLARM sends data each second, but a link can lose the data of up to 3 seconds. The limit
of 5 seconds thus prevents a status that changes back and forth.

A new connection first has the status "Not connected", until the device sends a known
sentence or the 5 seconds end. The attempts to connect to an absent device therefore do not
change the status.

The status describes only the connection. It does not show whether a FLARM has a GPS fix,
or whether Updraft uses the values of the device. A device that forwards the data of
another device has only one status for both.

The `ExternalDevices` topic contains the status. A changed status publishes the topic, but
does not persist the settings.

## Settings interface

`/settings/devices` shows the saved devices in core order. Each row shows its
connection type, endpoint, and enabled state. A Bluetooth row also shows the
current bonded-device name when Android reports one.

The row of an enabled device shows the connection status. While the device sends no usable
data, a hint below its endpoint tells the pilot what to check.

Without a connection to a Bluetooth device, the hint also tells the pilot that Bluetooth is
turned off, or that Updraft is not allowed to use it. Updraft asks Android for this when the
page opens, when the `ExternalDevices` topic changes, and when the pilot returns to the app.
When the pilot turns Bluetooth on in the quick settings of Android, the hint can thus stay
until the device connects.

On Android, a notice above the list explains why the internal GPS does not run:
location access is not allowed, location is off for the whole device, or the
device has no usable GPS receiver. The notice updates when the pilot returns to
the app, but not when the pilot only opens the quick settings of Android.

The list does not currently show data-source status or detected capabilities.

`/settings/devices/new` creates a device. `/settings/devices/[deviceId]` edits or
deletes one device. The TCP form requires a nonempty host and a port in
`1..=65535`.

On Android, Bluetooth creation uses the current bonded-device list. The page
distinguishes unsupported Bluetooth, denied permission, disabled Bluetooth, an
empty bonded list, and query failure. An existing unbonded device remains
editable and visible.

Controls show pending and failure states. A command failure keeps the published
device list unchanged.

## Data ingestion

Each external device owns one NMEA decoder and separate candidates for GPS,
pressure altitude, and true airspeed. A transport can provide more than one
domain. Different domains can select different devices.

Traffic is not a selected flight-data domain. The core merges accepted traffic
reports by target identity.

## Planned device management

The current interface does not include manual connection control, capability
chips, per-signal source overrides, BLE, USB, serial ports, UDP, device
profiles, NMEA output, vendor setting synchronization, or binary transfer
sessions. These functions remain product-scope items until a focused design
accepts them.
