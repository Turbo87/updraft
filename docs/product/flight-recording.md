# Flight recording

Status: Current behavior

Updraft records the current flight without pilot action. After a crash, an
Android process kill, or a relaunch, Updraft continues the same flight
recording.

## Recording

Each new fix of the selected source with a UTC value adds one sample. A sample
contains the UTC, the position, the MSL altitude, vario, vertical speed, netto,
relative vario, Estimated netto, Estimated relative vario,
[engine noise level](flight-data.md#engine-noise-level), terrain elevation, and
wind. A stale or unavailable value is empty. The recording also contains which
engine runs the pilot [removed](map-inspector.md#engine-run-details).

A fix starts a new recording when no recording exists. A fix also starts a new
recording when the system time is more than 3 hours after the system time of
the last sample. This covers a restart, a crash, and an app that was suspended
overnight. While the app runs, this rule also resets the wind and the other
fused values. A new recording replaces the previous recording with its removed
engine runs and resets task progress.

A fix with the same UTC as the last sample, or up to 30 seconds before it, is
not recorded. When the fix UTC jumps more than 3 hours forward or more than 30
seconds back, the core opens a question whether a new flight starts. A
confirmed [position jump](flight-data.md#position-jumps) also opens the
question. When a question is open already, the core keeps it. The
current recording continues until the pilot answers. Updraft records no fix
with a UTC before the last sample.

Every connected client shows the question as a modal dialog. The dialog blocks
the Flight View until the pilot answers. The system Back does not answer the
question and does not change the page. The dialog has no timeout. It states the cause,
for example "Position jumped 120 km" or "GPS time jumped back 3 days". An answer
from one client closes the dialog on all clients. The core does not store the
open question. After a restart, the position jump check opens it again when
the position is still far from the last restored sample.

The answer **New flight** starts a new recording at the next fix. It immediately
resets the wind, the other fused values, the
[values of the day](settings.md#values-of-the-day), and the [task progress](tasks.md). The task route
stays. The answer **Continue flight** keeps the current recording. See
[The wall clock starts a new recording, and data jumps ask the pilot](../adr/0005-the-wall-clock-starts-a-new-recording-and-data-jumps-ask-the-pilot.md).

The Main Menu always has a **New flight** action, because the pilot can set
values of the day without a recording. The action asks for a confirmation. After
the confirmation, it has the same effect as the answer **New flight**.

Updraft keeps only the current recording. It commits each sample in a separate
transaction. A committed sample survives an app crash and an Android process
kill. A power loss can remove the newest committed samples. A crash loses only
the samples that are not committed yet.

## Recovery

At startup, Updraft restores the recording before it connects to any device.
Updraft stores the system time with each sample. When it stored the last
sample more than 3 hours before the current system time, Updraft deletes the
recording. The next fix then starts a new recording. The fix time does not
affect this rule, so a replayed flight with an old date also continues after
a restart.

Otherwise, the next fix continues the restored recording. The wind of the last
sample is available directly after the restart. It counts as a wind
measurement at the restart time. Without an airspeed source, it stays
available until a new wind estimate replaces it. With an airspeed source, it
stays available for 30 minutes without a new wind measurement. The circling wind and the 20-second average
vario are not restored. They fill again in about 60 seconds and 20 seconds.

A removed engine run stays removed after the restart.

The core derives task progress from the restored recording, the task route, and the stored
accepted starts and selections of the pilot. The next point is the same as before the restart. See
[Ordered tasks](tasks.md).

## Storage faults

At startup, the database can fail to open, fail its integrity check, or have a
newer version than Updraft supports. Updraft then logs a warning, deletes the
database, and starts with an empty recording. When Updraft cannot create the
database, it logs an error, restores nothing, and does not record. When it
cannot read the samples, it logs an error and restores nothing.

When Updraft cannot write a sample, it logs a warning and continues to write
the next samples. When a write succeeds again, it logs this event. The recording
then has a gap. Navigation continues. Updraft shows no warning to the pilot.
