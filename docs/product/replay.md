# Replay

Status: Current behavior

A replay plays a recorded flight or a debug recording in Updraft with the full flight
analysis. Normal mode continues in the background. It keeps its devices, its flight
recording, and its task progress. Updraft shows either normal mode or one replay.

Pilots also use a replay to learn Updraft and to set it up. Changes of the lasting
setup therefore stay after the replay.

## Opening a file

The Replay row in the Main Menu opens the system file picker. During a replay, the
row shows the name of the file, and a new file replaces the replay.

The content of a file shows if it is a [debug recording](#debug-recordings). For all other
files, a name with the ending `.igc` selects the IGC format, and Updraft reads the rest as
NMEA. The [replay server](../development/replay.md) uses the same conversion for IGC and NMEA
files and documents it.

While Updraft reads the file, a dialog shows its name and a Cancel button. A tap outside of
the dialog does not cancel, because it can be the second tap of a double tap. The
progress bar has no percentage, because Updraft does not know how long this takes. A
IGC or NMEA file without usable GPS times causes an error message. The shown mode does not
change until the replay is ready, so an error or Cancel changes nothing.

The Flight View then opens, the map follows the glider, and the replay plays at the
speed of the flight from the start of the file. Updraft keeps no copy and no list of
the files from the file picker.

### IGC logs

Each finished file on the [Flights page](igc-log.md#flights-page) has a Replay button. A file in the
[public folder](igc-log.md#public-folder) of Android with more than 32 MB causes an error message.

### Debug recordings

The Debug recordings page is available in [developer mode](settings.md#developer-mode). The
sheet of a file on this page has a Replay action. It is not available for the file that
Updraft is writing.

A debug recording is a pcapng file with the ending `.pcapng.gz`, or `.pcapng` when it is not
compressed. The replay uses the data of all external devices and of the internal GPS. It ignores the
data of the internal barometer. Each
packet reaches the core with the same bytes and at the same distance in time as in the
original session. The recorded order of the devices sets the source priority. When the settings
of a connection changed during the recording, the data after the change comes first.

The replay starts at the first packet that it can use, also when the first GPS fix comes much
later. It ignores the microphone audio, data that Updraft sent, and data that it does not know.

A crash can cut a debug recording. The replay of a cut or damaged file ends at the damage. It
also ends after 512 MB of decompressed data, because the memory of a phone is limited. The log has
a warning in both cases. These files cause an error message:

- A file with more than one pcapng section. Updraft does not write such files.
- A file without data that the replay can use.
- A file on the Debug recordings page that is in the [public folder](../development/android.md#public-folder) of
  Android and has more than 200 MB. This limit protects the memory of the phone.

A debug recording contains no settings, no changes of the pilot, and no connection changes. The
replay uses the current settings, so it can differ from the original session.

## Controls

The replay bar is a card over the bottom of the map. It has:

- The [altitude graph](#altitude-graph) of the complete file.
- The Replay tag with the clock of the replay in UTC. A tap on it collapses the card.
  The tag then stays as a badge in the same place and also shows the speed or the pause. A tap
  on it opens the card again.
- Play and Pause.
- Single step, only during a pause and not during a [seek](#seek). It goes to the next GPS
  fix, or by 10 s when no fix arrives sooner.
- The speed: 1x, 2x, 5x, 10x, 20x, or 50x. The choice opens over the graph. A pause keeps the
  speed, and each replay starts at 1x.
- Stop, which ends the replay without a confirmation and shows normal mode. The map
  follows the ownship again. If the [map inspector](map-inspector.md#follow-mode-and-camera)
  is open, this waits until it closes.

The bar moves the other controls at the bottom of the map up when they do not fit
beside it. At the end of the file, the replay pauses on the last fix. Play does not
start it again from the beginning. It plays on after the pilot moves the replay back.

A violet badge in the header of each screen shows that a replay is active.

On a map with a width of at least 520 CSS pixels, for example on a tablet, the graph and
the buttons are in one row.

### Altitude graph

The graph shows the altitudes of the complete file. The part that the replay has played is
violet, and a mark shows the current position. The times below the line are in UTC.

The altitudes are GPS altitudes above MSL. The graph uses the pressure altitude only where
the GPS altitude is missing. It has at most 1,201 altitudes at equal intervals. In a flight
of 10 hours, the interval is 30 seconds, so a short peak can be missing.

Where the [engine](flight-state.md) ran, the area below the line has a deeper shade. The graph shows
the confirmed engine runs of the complete file from the start, so the pilot can go to them. The trail
shows a run only after the replay has reached it. When the active aircraft has
[no engine](aircraft.md#engine), the graph shows no engine runs. It also does not show a run that the
pilot [removed](map-inspector.md#engine-run-details), so it agrees with the trail. A short run is at least
3 CSS pixels wide, so that it stays visible.

Before the first GPS position, the graph shows "No position yet" and hatches this time. At
the end of the file, it shows "End of file". The collapsed badge shows the same texts.

### Seek

The pilot moves the replay to another time with a drag or a tap on the graph. During a drag,
the bar shows the time and the altitude at the finger. The replay continues until the pilot
releases the graph, and then goes to the last data at or before this time. An interrupted drag
changes nothing.

When the finger slides off the graph, the graph zooms in 10 times for fine positioning. The
pilot slides down, or up when the graph and the buttons are in one row. With a keyboard, the arrow
keys move the replay by 10 s, Page Up and Page Down by 5 minutes, and Home and End to the start and
the end of the file.

During a seek, the clock and the map keep the old position, and a label on the graph shows "Going
to" with the target. After 0.2 s, the label also shows the progress, and the collapsed badge shows a
ring. A new seek replaces the running one. Play, Pause, and the speed apply after the seek. Updraft
applies all other changes of the pilot after the seek, in their order.

A replay that plays continues after the seek. The state is the same as after the playback to this
time with the same setup. The [trail](flight-view.md) loads again. The traffic trails and the
[altitude graph of traffic](traffic.md#altitude-graph) are empty and grow again. The map inspector shows
[no age and no altitude](traffic.md#inspection-and-details) of a target that is not in the traffic at
the new time.

To go back, Updraft calculates the flight again from the start of the file. It uses the current
settings, the installed data, and the choices of the pilot:

- The task, the navigation target, and the pinned targets apply from the start of the file.
- The [selections of the next task point](tasks.md#selections) and the accepted [starts](tasks.md#start) before
  the new time stay, and the later ones are deleted. The time of the start counts, so a start stays also when the
  pilot accepted it after the new time. Updraft derives the next point and the reached points again.
- The QNH, MC, bugs, and the load keep their current values. In its [automatic mode](automatic-maccready.md), MC
  follows the flight again.
- The [removed engine runs](map-inspector.md#engine-run-details) stay removed.
- A water dump that started during the replay ends. The water is the amount that the pilot last
  entered.

## Time

A replay has its own clock, which starts at the first time in the file. It stops during
a pause and at the end of the file. The averages, the age of the data, the [dead
reckoning](flight-view.md#ownship-dead-reckoning), the fade of the traffic trails, and the 3-hour rule of the [flight
recording](flight-recording.md) use this clock. See [ADR
0009](../adr/0009-each-mode-has-its-own-clock.md).

In a debug recording, the times at which Updraft received the data drive the clock, and not the
GPS times. The clock shows the GPS time of the first fix with a date when this fix arrives. The
data before it keeps its distance in time. The clock differs from the GPS time later when the
time of a source pauses or jumps, for example in a simulator. Without a fix with a date, the clock
shows the receive times.

The clock does not go back when a time in the file goes back.

When the device is too slow, the clock runs slower than the selected speed. After a
delay of more than 250 ms, it continues from its position and does not catch up. This also
applies after Android froze the app. The clock also waits when it is 10 s ahead of the data
on the screen. Updraft never skips data of the file.

## Setup and data

| Scope | Values |
| --- | --- |
| Replay only, starts as a copy of normal mode | Active aircraft and configuration, MC with its automatic mode, bugs, water, water dump, QNH, task, navigation target, pinned targets, recent targets |
| Both modes, saved | Settings, aircraft with their [load](flight-setup.md#load), pilots, [buddies](traffic.md#buddies), [entered values](traffic.md#entered-values) of traffic, airspace, waypoints, FlarmNet data, basemaps, terrain |
| Locked | External devices |

A replay saves none of its own values. The next replay starts with a new copy.

The copy of the task has no selections of the next point and no accepted start, so a replay begins with the
start as the next point.

The pilot can add, change, and remove aircraft in a replay. An aircraft that the pilot
adds and flies becomes active in both modes. Updraft refuses to remove an aircraft or a
configuration that is active in normal mode or in the replay.

The replay shows the traffic in the file. It does not show the live traffic of normal
mode, also not from [WeGlide Live](traffic.md#weglide-live-reports). It uses the installed airspace,
waypoints, terrain, and FlarmNet data of today, also for an old flight.

The [names of traffic](traffic.md#names) come from the [entered values](traffic.md#entered-values),
from the file, and from the FlarmNet data. Thus a pin or a recent target can show its ID, although
normal mode knows a name from WeGlide Live.

The trail and the [contest scores](contest-scores.md) come from the replayed flight. They
exist only until the replay ends.

## Flight boundaries

A replay never asks about a [new flight](flight-recording.md), and the Main Menu does
not offer it. After a position jump or a time jump, the recording of the replay
continues. A gap of more than 3 hours in the file starts a new recording. This ends the
[selections of the next task point](tasks.md#selections) and the accepted [starts](tasks.md#start), also after a
seek back.

While a replay is active, the pilot sees no alert and no question of normal mode. An open
question of normal mode appears after the replay.
