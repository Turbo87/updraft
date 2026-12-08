# Debug recordings store device traffic as pcapng

A debug recording stores the data that normal mode exchanges with devices and
sensors. It is a gzip-compressed pcapng file. pcapng is the capture format of
Wireshark, and it meets these needs without a format of our own:

- Wireshark opens the file, and the
  [NMEA plugin](https://github.com/Turbo87/wireshark-nmea-stream) decodes the
  sentences.
- The format is established and documented, and other tools and libraries
  support it.
- One file holds the data of several devices, each as its own interface.
- Each packet has a timestamp, so the file keeps the time at which Updraft
  received the data.
- A packet holds raw bytes as they arrived, not only complete sentences. The
  file keeps partial, damaged, and unknown data, and a replay sends it through
  the real parsers.

Data from internal sensors has no byte stream, so a packet stores it as JSON.

## Considered options

- A plain NMEA log is easy to read. It needs our own additions for the device,
  the direction, and the receive time, and it has no place for data that is not
  a complete sentence.
- A capture of all core inputs, as proposed in
  [Sensors: Core input recording](https://github.com/Turbo87/updraft/issues/652),
  can reproduce a session exactly. It ties the file to the internal types of
  the core, and other tools cannot read it. A replay of a debug recording does
  not need to reproduce the session exactly.

## Consequences

- A debug recording contains no user inputs and no settings. A replay uses the
  current settings, so its derived values can differ from the original session.
- pcapng has no standard field for the device type, the transport, or the
  protocol. Updraft stores them as JSON in the interface description.
- The NMEA plugin must separate received and sent data before Updraft records
  sent data. Today it can join the two into one corrupt sentence.
