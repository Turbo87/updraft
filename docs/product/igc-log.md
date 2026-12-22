# IGC log

Status: Current behavior

On desktop, Updraft writes one IGC file for each flight without pilot action. The file has the
position data and the pressure altitude of the [sources](flight-data.md#sources-and-priority) that
navigation selects. They can be different devices. Updraft never deletes these files. On Android,
Updraft writes no IGC files yet.

The files are not signed, and the app has no page for them yet. They are in the folder `igc-logs` in
the application data directory. The IGC log is separate from the
[flight recording](flight-recording.md), which Updraft keeps only for the current flight.

## Start

The file starts when the takeoff is confirmed, or when Updraft confirms that the app started in the
air. It contains the fixes of the last 2 minutes before the confirmation. It begins with the first of
these fixes that has an altitude. When no fix has one, it begins with the first fix.

The IGC log detects the takeoff and the landing with the rules of the [flight state](flight-state.md),
but only from its own fixes. Its vertical speed is the change of the pressure altitude between two
records. When one of them has no pressure altitude, or when the two values come from different devices,
it uses the change of the GNSS altitude. It uses no terrain elevation.

## End

The file ends when one of these conditions is true:

- The landing is confirmed, and all fixes of the last 5 minutes are at most 15 m from the newest fix.
  The 5 minutes start at the landing at the earliest. Time without a fix counts as time without
  movement.
- 3 hours or more pass between two fixes in GNSS time, or no fix arrives for 3 hours. The detection
  then starts again, so a glider in flight gets a new file.

The **New flight** action and the question about a new flight do not affect the IGC log.

When the app exits in flight, the file has no record for its end.

## Restart

After a restart, Updraft continues the newest file when it has no end. The newest file is the last
written one with the serial ID of the app. The missing time stays visible as a gap. The header does not
change, also when the pilot or the aircraft is different after the restart.

The first fix after the restart needs a second fix that confirms it. The rules for the [end](#end) then
use the pause in GNSS time:

- When the landing was confirmed before the restart, and the last movement was at least 5 minutes ago,
  the file ends with `LXUPEND:LANDING`. This also applies when the glider is at another place now.
- After 3 hours or more, the file ends with `LXUPEND:LONG PAUSE`.
- After a shorter pause, the file continues.

A flight after the end gets a new file. When this flight is already in the air, the file has no takeoff.

Without a fix, Updraft does not know the pause and does not use the device clock for it. It counts only
the time while the app runs, so the file can stay without an end until the next fix.

Updraft removes an incomplete last line and ignores other damaged lines. It does not continue or change
a file that has no usable fix, or that another app instance has open. A flight then gets a new file.

## Fixes

The file has one `B` record for each second, with the first fix of this UTC second. RMC and GGA
sentences of one device with the same time are one fix. Updraft waits 1.5 s for the second sentence.

When one sentence of a fix reports no fix, an estimated position, or a manual position, the fix does not
count. Navigation still uses estimated and manual positions. Simulated positions count, so the flights of
a flight simulator also get files.

- **Time:** the time of the fix, with 3 digits for the fraction of the second in the extension `TDS`.
  The RMC sentence supplies the date. A fix without a date gets it from the fixes before it in an open
  file, and otherwise from the device clock. The first fix after a restart also gets it from the device
  clock.
- **Altitude:** the height above the WGS84 ellipsoid. A fix without an altitude has the validity `V` and
  the altitude `00000`.
- **Pressure altitude:** the value of the selected
  [pressure altitude source](flight-data.md#pressure-altitude) that arrived nearest to the fix, at most
  1 s before or after it. Devices send no measurement time, so Updraft compares the arrival times.
  Without such a value, the record has `00000`.
- **Extensions:** `SIU` has the number of satellites from the GGA sentence. `FXA` and `ENL` are always
  `???`, and `SIU` is `??` when it is not available.

When navigation changes one of the sources in flight, the file continues with the new source. A loss of
GNSS leaves a gap in the file.

The first valid fix has the event `BFIUN`, because Updraft does not know the state of the blind flying
instruments. `LXUP` records are comments of Updraft. Their times are UTC:

- `LXUPTAKEOFF:<time>` for each confirmed takeoff. A start in the air has none.
- `LXUPEND:LANDING,<time>` with the time of the landing, or `LXUPEND:LONG PAUSE`.

## Order of time

Each record is later than the one before it. Updraft ignores an earlier fix and keeps the file.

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
  so two app instances do not use the same number. After number 99, Updraft writes no more files for this
  date.

The header follows version 3.0 of the IGC specification and contains the version and the commit of the
app. It has the values from the start of the file, so a later change of the pilot or the aircraft affects
only the next file:

- **`PLT`:** the name of the active [pilot](pilot.md).
- **`GTY`:** the type of the active [aircraft](aircraft.md#identity), without its configuration.
- **`GID`:** the registration.
- **`CID`:** the competition ID. Without one, the line is missing.

The other lines stay, with an empty value, when Updraft does not know the value. The example aircraft gives
an empty type and registration. The file still has a competition ID that the pilot entered for it. The line
for the second person is always empty, because Updraft stores no name for this person.

Updraft forces the file to the disk after the start, every 10 s, and at the end. A power loss can delete
about 10 s of the flight. When Updraft cannot write, it removes an incomplete line, keeps the missing text
in memory, and tries again every 10 s. The app log contains the error. Updraft shows no warning to the
pilot.

## Limits

- When the glider lands while the app does not run, the landing gets the time of the first fix after
  the restart. The app can also exit before it confirms the landing. The next flight is then in the same
  file when the pause is less than 3 hours.
- After a restart, Updraft also ignores the fixes that are earlier than the last fix in the open file.
  A flight simulator with an earlier start time, or a wrong date in the file, can thus prevent the files
  of later flights. This ends when the time is later than the last fix, or when the app runs for 3 hours.
- The file does not show which device supplied the pressure altitude. When the source changed often, the
  landing after a restart can be late or missing.
- On Windows, other programs cannot read the open file, because Updraft locks it.
- When the app starts in the air and the glider flies slowly without a change of the height, the
  confirmation can take more than 2 minutes. The file then does not contain the first part of the flight.
- A drive can start a file. About 40 km/h on a hill is sufficient.
- Two flights with less than 5 minutes on the ground between them are in one file.
- A real pressure altitude of 0 m is also `00000`. A program that reads the file cannot distinguish it
  from a missing value.
- Without a source for the pressure altitude, a GNSS altitude that drifts on the ground can delay the end
  of the file.
