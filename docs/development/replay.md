# Replay Server

Status: Current development tool

The `updraft_replay` command-line tool serves recorded flight data as a timed
NMEA byte stream over TCP. It supports development and manual testing of Updraft
device connections. It is not the in-application [replay](../product/replay.md).

The library of the same crate loads the files. It also works without the `cli`
feature, which builds the tool and is on by default.

## Run the server

Use an NMEA or IGC input file:

```console
cargo run -p updraft_replay -- testdata/nmea/basic.nmea
cargo run -p updraft_replay -- testdata/igc/basic.igc
```

The command accepts:

```text
updraft_replay [--listen <ADDRESS>] [--loop] [--skip <SECONDS>] <FILE>
```

The default address is `127.0.0.1:4353`. Configure an enabled TCP external
device in Updraft with the same address.

`--skip` starts the first pass at the specified elapsed replay time. It fails
when the value is greater than the replay duration. `--loop` restarts later
passes from the beginning.

The server starts its replay clock after it binds the TCP listener. A client
receives events from the current replay position after it connects. Multiple
clients receive the same later events. A slow or disconnected client does not
stop playback for other clients.

## NMEA input

An `.nmea` file keeps its original bytes. Valid RMC or GGA UTC timestamps divide
the bytes into replay events. The first timestamp defines replay time zero.

The file must contain at least one valid timestamp. RMC sentences with a valid
fix supply the dates, so a later day in the same file keeps its distance in
time. Dates from a receiver without a fix can be wrong, and the replay ignores
them.

A timestamp without a date gets the date that puts it nearest to the timestamp
before it. The first date in the file also applies to the timestamps before it.
A file without a date starts on the UTC date when the tool loads it. In such a
file, data after a gap of more than 12 hours can stay at the old replay
position.

A backward timestamp change stays at the current replay position and produces
one warning.

## IGC input

An `.igc` file converts supported IGC records and extensions to NMEA sentences.
The file must contain at least one usable B record after a valid `DTE` header.
B and K records before the first valid `DTE` header are invalid. The first
usable timestamp defines replay time zero.

The conversion can produce RMC, GGA, PGRMZ, LXWP0, LXWP1, PLXVS, and PCAID
sentences. PCAID contains the unchanged value of the `ENL` extension.
Available IGC fields determine which values appear. Unsupported records do not
produce replay data. Invalid mapped records and fields produce warnings when a
usable replay can continue. An extension value of only `?` characters is not
available. The conversion omits it without a warning.

Naviter recorders with firmware up to `3.11.0+3589` write wind speeds in the
wrong unit and limit them to 9.99 km/h. The conversion omits these speeds without
a warning and keeps the wind direction.

When the file does not declare the `GSP` or `TRT` extension, the conversion
derives the missing ground speed or track. It uses the straight line between the
valid fix before and the valid fix after, because this direction stays close to
the track in a turn. The first and the last fix have only one such neighbor. A
neighbor more than 5 seconds away does not count, so a file with a longer fix
interval gives no derived values. The derived track is empty while the position
does not change.

The IGC reader dates each B and K record from the `DTE` header, also after
midnight UTC. IGC playback then clamps backward time steps like NMEA playback.

## Excluded behavior

The tool does not control Updraft, seek after startup, change playback speed,
record device input, or provide a user interface.

## FLARM position correction

NMEA replay preserves the raw sentence order and GPS timestamps. Untimed
sentences share the preceding GPS event's delivery time. The core identifies
FLARM traffic cycles from sentence contents and order, so the experimental
position correction also works with these replay batches. Replay does not need
a two-second scheduling shift for this correction. Altitude projection uses
the interval between GGA timestamps. Target projection uses the cycle timestamp
and latest GPS timestamp. Corrected target altitude samples also use GPS
intervals for climb averages, so playback speed does not change those averages.
Report age still uses delivery time. GPS-only updates do not move targets or
add vario samples. A target holds its position until the next traffic report.

The recording does not preserve exact arrival times within a GPS interval.
Replay cannot restore those times. This limitation remains relevant to report
age and reception-based calculations. Missing cycle markers also make reference
selection uncertain. The core can infer a new cycle when a target repeats after
one second of GPS progress. This uses sentence order and adds no replay delay.
Reports before that repeated target retain their original reference.
Replay skips begin with the available sentences and use the normal fallback
until a usable reference exists.
