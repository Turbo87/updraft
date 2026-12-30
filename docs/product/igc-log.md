# IGC log

Status: Current behavior

Updraft writes one IGC file for each flight without pilot action. The source of the data depends on the
platform:

- **Android:** the file has only the fixes of the internal GNSS receiver and the pressure altitude of the
  internal barometer. External devices do not change it, also when navigation uses them. Without a
  barometer, the file has no pressure altitude.
- **Desktop:** the file has the position data and the pressure altitude of the
  [sources](flight-data.md#sources-and-priority) that navigation selects. They can be different devices.

Updraft never deletes these files automatically. On desktop, they are in the folder `igc-logs` in the
application data directory. On Android, Updraft [signs](#signature) each file after its end, and then
[moves](#public-folder) it to a folder that other apps and a computer can reach. The
[Flights page](#flights-page) lists the files.

The IGC log is separate from the [flight recording](flight-recording.md), which Updraft keeps only for
the current flight.

## Start

The file starts when the takeoff is confirmed, or when Updraft confirms that the app started in the
air. It contains the fixes of the last 2 minutes before the confirmation. It begins with the first of
these fixes that has an altitude. When no fix has one, it begins with the first fix. It never begins
before the last landing.

The IGC log detects the takeoff and the landing with the rules of the [flight state](flight-state.md),
but only from its own fixes. Its vertical speed is the change of the pressure altitude between two
records. When one of them has no pressure altitude, or when the two values come from different devices,
it uses the change of the GNSS altitude. It uses no terrain elevation.

## End

The file ends when one of these conditions is true:

- The pilot [stops](#stop) it.
- The landing is confirmed, and all fixes of the last 5 minutes are at most 15 m from the newest fix.
  The 5 minutes start at the landing at the earliest. Time without a fix counts as time without
  movement.
- 3 hours or more pass between two fixes in GNSS time, or no fix arrives for 3 hours. The detection
  then starts again, so a glider in flight gets a new file.
- The pilot [quits](#quit) Updraft after the landing.

The **New flight** action and the question about a new flight do not affect the IGC log.

### Quit

A quit on the ground ends the file immediately with the landing. The landing does not need to be
confirmed. A standstill of about 10 s is sufficient.

A quit in flight does not end the file, because the pilot can restart the app after a problem. The file
then has no record for its end, and Updraft continues it after the [restart](#restart). This also applies
when the app ends without a quit, for example after a crash.

### Stop

Stop on the Flights page ends the file with all fixes that arrived. Updraft asks for a confirmation,
because a stop in flight loses the rest of the flight.

After a stop in flight, the next file needs a confirmed landing and a new takeoff, or a pause of 3 hours
or more in GNSS time. A hover does not count as a landing. After a stop on the ground with a confirmed
landing, the next takeoff starts a new file.

## Restart

After a restart, Updraft continues the newest file when it has no end. The newest file is the last written one
with the serial ID of the app. Updraft never continues a [public file](#public-folder). The missing time stays
visible as a gap. The header and the [declared task](#task) do not change, also when the pilot, the aircraft,
or the task is different after the restart.

The first fix after the restart needs a second fix that confirms it. The rules for the [end](#end) then
use the pause in GNSS time:

- When the landing was confirmed before the restart, and the last movement was at least 5 minutes ago,
  the file ends with `LXUPEND:LANDING`. This also applies when the glider is at another place now.
- After 3 hours or more, the file ends with `LXUPEND:LONG PAUSE`.
- After a shorter pause, the file continues.

A [stop in flight](#stop) also holds after a restart when the pause is less than 3 hours. The pause
starts at the last fix in the file. When the glider already stood still for about 10 s at the end of the
file, the stop counts as a stop on the ground. This also applies to a stop before the first fix after a
restart.

On Android, the newest file can be a public one when no private file continues. Updraft then uses only its
stop in flight or its landing. It ignores public files without an end, unusable ones, and ones with more than
32 MB. It reads at most the 10 newest public files, because other apps can add any number of them.

A flight after the end gets a new file. When this flight is already in the air, the file has no takeoff.

Without a fix, Updraft does not know the pause and does not use the device clock for it. It counts only
the time while the app runs, so the file can stay without an end until the next fix.

Updraft removes an incomplete last line and ignores other damaged lines. It does not continue or change
a file that has no usable fix, or that another app instance has open. A flight then gets a new file.

## Fixes

The file has one `B` record for each second, with the first fix of this UTC second. Updraft writes it
1.5 s after the fix arrived.

On Android, a position from another app (a mock location) is not a fix, although navigation uses it.

On desktop, RMC and GGA sentences of one device with the same time are one fix. When one sentence of a
fix reports no fix, an estimated position, or a manual position, the fix does not count. Navigation still
uses estimated and manual positions. Simulated positions count, so the flights of a flight simulator also
get files.

- **Time:** the time of the fix, with 3 digits for the fraction of the second in the extension `TDS`.
  On desktop, the RMC sentence supplies the date. A fix without a date gets it from the fixes before it
  in an open file, and otherwise from the device clock. The first fix after a restart also gets it from
  the device clock.
- **Altitude:** the height above the WGS84 ellipsoid. A fix without an altitude has the validity `V` and
  the altitude `00000`.
- **Pressure altitude:** the value that was measured nearest to the fix, at most 1 s before or after it.
  Without such a value, the record has `00000`. On Android, Updraft compares the measurement times, and it
  converts the pressure with the ICAO standard atmosphere and 1013.25 hPa. On desktop, the value comes from
  the selected [pressure altitude source](flight-data.md#pressure-altitude). Devices send no measurement
  time, so Updraft compares the arrival times.
- **`SIU`:** the number of satellites in use, or `??` when it is not available. This also applies to a fix
  without an altitude that has 0 satellites. On desktop, the number comes from the GGA sentence.
- **`FXA`:** the radius in meters that contains the true position with a probability of 95 %, at most
  `999`. Android reports a radius for 68 %, and Updraft multiplies it by 1.62. Without a radius above 0,
  and always on desktop, it is `???`.
- **`ENL`:** the [engine noise level](#engine-noise-level) that was measured nearest to the fix, at most
  1 s before or after it. Without such a level, it is `???`.

When navigation changes one of the sources in flight, the file continues with the new source.

The first valid fix has the event `BFIUN`, because Updraft does not know the state of the blind flying
instruments. `LXUP` records are comments of Updraft. Their times are UTC:

- `LXUPKEY:<ID>` after the header when the file has a [signing key](#key). The ID has 16
  hexadecimal digits.
- `LXUPTAKEOFF:<time>` for each confirmed takeoff. A start in the air has none.
- `LXUPEND:LANDING,<time>` with the time of the landing, `LXUPEND:STOPPED`, or `LXUPEND:LONG PAUSE`.

### Engine noise level

On Android, Updraft calculates the engine noise level from the sound of the microphone, four times per
second. On desktop, `ENL` is always `???`. The level of an external device never goes into the file. The
file does not show whether the engine runs. A program that reads it decides this from the level. Updraft
also uses the level of the microphone for its own [detection of engine runs](flight-state.md#detection)
while no external device supplies one.

The measurement runs while the app runs, also on the ground and also when the active aircraft has no
engine. The pilot can turn it off in the [settings](settings.md#flights-settings). Updraft does not store
the sound. Only a [debug recording](../development/android.md#microphone-audio-in-debug-recordings) can
contain it.

`ENL` is `???` while Updraft gets no sound. The file is otherwise complete. This has these reasons:

- The pilot turned the measurement off, or did not allow the microphone.
- Android withholds the sound, for example during a call, while another app records, or while the
  microphone of the phone is blocked. The level returns after that without an action of the pilot.
- The microphone had an error. Updraft then tries again every 10 s.

### Satellites

On Android, the file has an `F` record with the IDs of the satellites in use at the first fix, at the first
fix after a [restart](#restart), and every 5 minutes. When no ID is known, for example during a loss of GNSS,
the record waits for the next fix with an ID. On desktop, the file has no `F` records.

The IDs are 01 to 32 for GPS, and the orbital slot plus 64 for GLONASS. The record does not contain the
satellites of other systems, because their numbers overlap. It also does not contain a GLONASS satellite
when Android does not know its slot. `SIU` counts all satellites, so it can be higher than the number of IDs.

### Loss of GNSS

The next fix is due 1 s after the last one. When it is more than 0.5 s late, GNSS counts as lost. The
file then has one `B` record for each second with a new pressure altitude. Without one, and thus always on
a phone without a barometer, the file has a gap.

This record has the validity `V`, the last known position, the GNSS altitude `00000`, and the
satellite count `00` in `SIU`. This count distinguishes it from a fix without an altitude. It also has the
engine noise level. Its time is the time of the last fix plus the time that passed since then. Updraft
writes it 1.5 s after the fix was due. A late fix of the same second that arrives before that replaces it.

These records are not fixes. They show no landing and no movement, and the pause of 3 hours starts at the
last fix. The file has none before the first fix, and none between a restart and the first fix.

## Order of time

Each record is later than the one before it. Updraft ignores an earlier fix and keeps the file. This also
applies to a fix that is earlier than the last record for a [loss of GNSS](#loss-of-gnss).

Without an open file, a fix that is more than 30 s earlier than the last one starts the detection again,
and Updraft forgets the fixes before it. A wrong time before the takeoff then does not prevent the file.

A fix that is more than 30 s ahead of the expected time counts only when the next fix confirms it. The
first fix after an app start also needs this confirmation.

## Files

A name such as `2026-12-22-XUP-K7M2QX-01.igc` has the UTC date of the first fix, the manufacturer code
`XUP`, the serial ID, and the flight number.

- **Serial ID:** 6 random capital letters and digits. Updraft makes it at the first start and stores it in
  the file `serial-id` in the same folder. An unusable ID is replaced.
- **Flight number:** the highest number of the day plus one. Updraft selects it when it creates the file,
  so two app instances do not use the same number. When the pilot deletes the file with the highest number,
  the next flight of this day gets the same name. After number 99, Updraft writes no more files for this date.
  On Android, the files in the [public folder](#public-folder) also count. Without access to this folder, or
  when its highest number is 99 or more, only the private files count.

The header follows version 3.0 of the IGC specification and contains the version and the commit of the
app. It has the values from the start of the file, so a later change of the pilot or the aircraft affects
only the next file:

- **`PLT`:** the name of the active [pilot](pilot.md).
- **`GTY`:** the type of the active [aircraft](aircraft.md#identity), without its configuration.
- **`GID`:** the registration.
- **`CID`:** the competition ID. Without one, the line is missing.
- **`RHW`:** the manufacturer and the model of the phone, such as `samsung SM-S911B`. Empty on desktop.
- **`GPS`:** the name of the internal GNSS receiver. Empty on desktop, before Android 9, and when the phone
  does not supply it.
- **`PRS`:** the manufacturer and the name of the internal barometer, such as `STMicro,lps22hh`. The IGC
  specification also wants the maximum altitude, but Android does not supply it. Empty on desktop and on a
  phone without a barometer.
- **`ALP`:** `NIL` on a phone without a barometer, because the file has no pressure altitude. Otherwise
  `ISA`.

Updraft cuts each of these texts, and the names of the [task](#task) points, after 100 characters. Some
programs read a very long line as two lines.

The other lines stay, with an empty value, when Updraft does not know the value. The example aircraft gives
an empty type and registration. The file still has a competition ID that the pilot entered for it. The line
for the second person is always empty, because Updraft stores no name for this person.

Updraft forces the file to the disk after the start, every 10 s, and at the end. A power loss can delete
about 10 s of the flight. When Updraft cannot write, it removes an incomplete line, keeps the missing text
in memory, and tries again every 10 s. The app log contains the error. The Flights page shows it until a
write succeeds. The map shows no warning.

### Task

A file declares the [task](tasks.md) with `C` records when the task has at least two points. The task also
counts when it is finished, or when navigation follows another target.

The file has the last task from before its first takeoff. While the [detection](#start) of the IGC log says
that the glider is in the air, a change of the task affects only the next file. This also applies while the
takeoff is provisional. When a provisional takeoff disappears, for example after a fast taxi, the newest
task counts again. An open file never changes its declaration. Navigation always uses the newest task.

- **Time:** the UTC of the last change of the route, or of the moment when the pilot opened the task if this
  is later. It comes from the device clock. An old task that stays open is thus visible as old. The
  declaration has the time of the first fix in the file when Updraft does not know this time, or when the year
  is not from 1993 to 2092.
- **Points:** the names and the positions of the start, the turnpoints, and the finish. The IGC
  specification shows words such as `START` before the names. Updraft leaves them out, because other
  recorders do not write them, and programs would show them as a part of the name.
- **Free points:** a point without a waypoint has the name "Free point" with a number, for example "Free
  point 2". The numbers count from 1 in the order of the task, and free points at the same place have the
  same number. The name is in the language of the app at the start of the file.
- **Fixed values:** the positions of the takeoff and the landing are zeros, because the task does not
  contain them. The flight date is also zeros, and the task number is `0001`.
- **Name of the task:** the file does not contain the [name](tasks.md#storage) that the pilot gave to the task.

### Public folder

On Android, the files are first in the private folder `no_backup/igc-logs` of the app. Android does not include
this folder in a backup. Updraft moves each finished file to the folder `flights` in the
[public folder](../development/android.md#public-folder). The name and the modification time do not change. Other
apps, the user, and a computer can read, change, and delete the files there.

A file is finished when it has an [end](#end) and its signature is settled. The signature is settled when the file
is signed, or when it can never get a signature, for example without a key. When an attempt fails and another
one is possible, the file stays private until a later attempt settles it.

A file without an end stays private while it is the newest one and Updraft can continue it. When a newer file
exists, Updraft moves the older one first. When this fails, the newer ones also stay private, because the next app
start would otherwise continue the older one. Updraft also moves a file without a usable fix.

Updraft moves the files in the background, and a [quit](#quit) does not wait for it. A move never replaces a public
file. When a public file with other content has the same name, the private file stays, and the app log has a
warning. After an error, the private file also stays, and Updraft tries again at the next app start. Each app
start moves all finished files that are still private.

Updraft never changes or signs a public file. It ignores public files with other names, and imports nothing from
the folder.

## Signature

Updraft signs the files only on Android. The signature shows if a file is unchanged. It also shows if an
official Updraft app wrote the file on a phone with a locked bootloader and unchanged Android software.
The tool `updraft_igc_signature` checks this. No contest accepts these files yet.

Updraft signs a file once, after its [end](#end). A file that the pilot stopped in flight also gets a
signature, and its line `LXUPEND:STOPPED` shows the stop. In the same step, the header line
`HFFRSSECURITY SUSPECT: NOT SIGNED` changes to `HFFRSSECURITY OK`, and the `G` records with the signature
and the certificates follow the last line. Updraft checks the signed file with the rules of the verifier
before it replaces the old one. When this check fails or the key is lost, the file stays unsigned.

A crash, a quit, or an error of the phone can prevent the signature. Updraft then tries again at the next
app start, when the pilot returns to the app, and when Android confirms the internet access of a network.

A signature never delays the record of the flight. At a [quit](#quit), Updraft waits at most 2 s for the
last lines and the signature together.

The signature does not cover `HO`, `M`, and `N` lines, and `L` lines of other programs. Observers and
programs can thus add such lines after the flight, but not change the others.

### Key

Each file has a key of its own in the secure hardware of the phone. Google certifies the key, the app, and
the state of the phone.

Updraft keeps one key ready for the next file, the **waiting key**, because the creation can take about
20 s. A file takes this key when it starts. Without a valid waiting key, the file has no key, and Updraft
never adds one later. The waiting key stays when the app exits.

A key is valid when it obeys the rules of the verifier for the certificates at this time. The phone must
thus have a locked bootloader, unchanged Android software, and certificates from Google that are not
blocked. Only the official app and debug builds get a valid key.

Updraft creates a key when none waits. It replaces a valid one from another version of the app, and one
with certificates that expire in less than 1 hour. The old key stays until the new one is ready. It also
stays when Google supplies no certificates that last longer. Updraft tries this at these times:

- at the app start
- when the pilot returns to the app
- when Android confirms the internet access of a network
- after a file took the key
- when the last hour of the waiting key begins, and when the key expires

At the app start, Updraft deletes each key that is not the waiting key and that belongs to no unsigned private
file. When it cannot read the folder or one of the files, it deletes no key.

The phone gets certificates for about two weeks from Google when it is online. In this time, it can create
keys offline.

## Flights page

The Main Menu opens the page at `/flights`.

On Android, a notice at the top explains why the internal GPS does not run, because no file is possible
without it. It has the same reasons and the same limits as the notice in the
[device settings](devices.md#settings-interface). The page also says that a backup does not contain the
files and that an uninstall deletes them. An empty page does not say this.

On Android, a line at the top shows when no valid key waits for the next file. While Updraft creates one,
the line has a spinner. After a failed attempt, it shows the reason:

- Google has [revoked](../../CONTEXT.md) the certificates of the phone.
- Android reports no network, or did not confirm its internet access. The line tells the pilot to connect to
  the internet. The text also changes when the network changes later.
- For all other reasons, the line only says that the phone cannot sign new flights at the moment.

The page shows no line while a valid key waits, also when Updraft replaces it. The line is about new flights.
When the present flight has no key, the page does not show this.

The file of the present flight has a card at the top with the date, the takeoff time, and Stop. During a
[replay](replay.md), Stop is disabled, but Updraft continues to write the file.

The other files are in a list with the newest takeoff first. Each has its date, its takeoff time, its
duration, a Replay button, and a menu with [Delete](#delete) and Show in folder. On Android, the menu has
Share in place of Show in folder. All dates and times are in the time zone of the device.

- **Takeoff time:** the first `LXUPTAKEOFF` time, or the first fix when the file has none.
- **Duration:** the time from the takeoff to the landing in `LXUPEND:LANDING`. Without this landing, it
  goes to the last fix.
- **Shield:** the file has a [signature](#signature). It appears when the signature is complete, also while
  the page is open. The page does not check if the signature is still valid. Only Android shows it.

A flight simulator can use any date, so its newest flight can be far down in the list. A file without a
usable time shows only the UTC date from its name.

The list has all files of Updraft, also with another serial ID. On Android, it has the private and the
[public](#public-folder) files. A file that is in both folders appears once, and Updraft then uses the private one.
A public file with more than 32 MB shows only the UTC date from its name, and it has no replay. It ignores files with other
names, such as copies. A file that another app instance writes looks like a finished file. On Windows, it
shows only the UTC date, because the other instance locks it.

Replay opens the file as a [replay](replay.md), also during another replay. A file that another app
instance writes plays up to its present end. On Windows, it causes an error. Replay is also available for
a file without a usable time, because the replay accepts more files than the list.

### Delete

Delete asks for a confirmation and removes the file from the device. It is also available during a replay,
and a replay of the file continues. Updraft refuses to delete a file that it or another app instance still
writes, signs, or [moves](#public-folder). On a file system without file locks, it refuses to delete all files.

On Android, Delete removes the file from both folders. When the public file has other content than the private
one, the public file stays and appears in the list. Delete also ends the access that other apps got to the public
file through Share or the [file picker](../development/android.md#file-picker).

## Limits

- After Android closed the window of the app, the app can neither create a key nor sign, although it still
  writes the files. Only the next flight then gets a key, until the pilot opens the app again.
- No line of a signed file proves that the file has the complete flight, and the clock of the phone proves
  no time. Android and not the secure hardware supplies the name of the app, so an attacker can falsify it
  on a phone with a known security hole.
- A signed file shows the exact Android version of the phone. The certificates also connect the files of
  one app installation for about two weeks, but the serial ID already does this.
- The files of debug builds have a signature, but the verifier rejects them.
- After a stop in flight, a second flight can stay without a file. This occurs when the app starts again
  less than 3 hours after the stop, and the glider is already in the air or takes off in the next minute.
- After a restart, a stop in the landing roll or in the first 10 s after it counts as a stop in flight,
  because the file does not show the landing.
- After a stop in flight, a fix that is more than 30 s earlier than the last one starts the detection
  again. A hover of 5 s can then count as a landing. A flight simulator that starts a flight in the air at
  an earlier time gets no file until the next landing.
- After a restart, Updraft uses the newest file that is left. When the pilot stopped a flight and deleted
  its file, a restart in the same flight thus gives a new file.
- When the pilot deletes the newest file, an older stop in flight can apply again after a restart. The next
  flight then gets no file when the glider is already in the air or takes off in the next minute. This
  normally ends 3 hours after the last fix before that stop.
- When the app started in the air, the card shows the first fix as the takeoff. A later takeoff in the same
  file changes the takeoff time in the list, but in the card only after a restart.
- After a restart, a file without an end shows as the present flight until the first fixes arrive, also when
  the flight is over. Replay and Delete are available after Stop ends this file.
- When Updraft cannot write the end of a stopped file before the app exits, the stop is lost. A restart can
  then continue the file.
- A task stays open until the pilot removes it or opens another one. The file of the next flight or of another pilot thus
  declares the same task.
- When the detection starts in the air, the file can declare a task that the pilot entered in the air. This
  occurs at an app start in flight and after a pause of 3 hours. The file then has no `LXUPTAKEOFF` line for
  the start of the flight.
- The detection sees a takeoff only after some seconds of the ground roll, so a task change in this time is
  still declared. When GNSS is lost for more than 30 s before the takeoff is confirmed, a provisional
  takeoff disappears. A task change in the air can then be declared, until the detection sees the flight
  again.
- The time of the declaration can be after the flight, because it comes from the device clock and not from
  the fixes. This occurs with a wrong device clock, and with a flight simulator that uses another date.
- A task with more than 99 turnpoints is declared with its first 99 turnpoints and its finish.
- When Updraft leaves out a damaged point of the stored task, the declaration has the other points and the
  time of the complete task.
- When Updraft moves a file directly after the pilot shared it, the other app can fail to read it. A new Share works.
- After flight number 99, the Flights page shows no error, although Updraft writes no file.
- A replay shows no position for a fix without an altitude and during a loss of GNSS, because the file
  marks these records as invalid.
- When the source sends less than one fix each second and the file has a pressure altitude, it shows a loss
  of GNSS between two fixes. This also occurs when a phone skips a single fix.
- When GNSS is lost until the end of the file, the duration on the Flights page ends at the last fix.
- When the glider lands while the app does not run, the landing gets the time of the first fix after
  the restart. The app can also crash before it confirms the landing. The next flight is then in the same
  file when the pause is less than 3 hours.
- A quit during a hover of about 10 s or more ends the file. After a restart, the rest of the flight gets
  a new file.
- After a restart, Updraft also ignores the fixes that are earlier than the last fix in the open file.
  A flight simulator with an earlier start time, or a wrong date in the file, can thus prevent the files
  of later flights. This ends when the time is later than the last fix, or when the app runs for 3 hours.
- On desktop, the file does not show which device supplied the pressure altitude. When the source changed
  often, the landing after a restart can be late or missing.
- On Windows, other programs cannot read the open file, because Updraft locks it.
- On a phone without a barometer, the GNSS altitude decides about the takeoff and the landing, together with
  the position. When this altitude changes by more than 3 m on the ground, the landing can be late or
  missing. The next flight can then be in the same file.
- The barometer of a phone measures the pressure in the cockpit. The airspeed, the vents, and the canopy
  change this pressure, so the pressure altitude is less exact than the one of a device with a static port.
- When Android delivers the fixes more than about 2.5 s late, records for a loss of GNSS replace them.
- After a start or a gap of the sound, the engine noise level needs about 2 s to reach the level of a
  running engine. The records of this time have a lower level.
- A jet turbine often gets a low engine noise level. A sound with similar tones, such as the engine of a tow
  plane, can get a high one.
- When Android refuses the access to the barometer, the records have no pressure altitude, although the
  header names the barometer.
- When the location is switched off in flight, or when another app supplies the position, the file has
  records for a loss of GNSS.
- On Android, a switched-off location, a missing permission, and mock locations prevent the file. The page
  shows no reason for mock locations.
- When Android ends the app in flight, the file has a gap until the pilot opens the app again.
- When the app starts in the air and the glider flies slowly without a change of the height, the
  confirmation can take more than 2 minutes. The file then does not contain the first part of the flight.
- A drive can start a file. About 40 km/h on a hill or 72 km/h on a flat road is sufficient. A phone still
  records in the background until the pilot quits Updraft.
- Two flights with less than 5 minutes on the ground between them are in one file.
- A real pressure altitude of 0 m is also `00000`. A program that reads the file cannot distinguish it
  from a missing value.
- Without a source for the pressure altitude, a GNSS altitude that drifts on the ground can delay the end
  of the file.
