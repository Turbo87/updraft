# Settings

Status: Current behavior

Updraft stores application-wide settings in the Rust core. The Tauri shell
loads and persists one complete settings snapshot. The frontend presents the
current settings topic and sends typed commands for changes.

## Navigation

The Flight View Menu control opens the Main Menu at `/menu`. It links to these
pages:

- `/navigation`
- `/task-panel`, the [task panel](tasks.md#task-panel), or `/task`, the
  [task editor](tasks.md#task-editor), while the task has fewer than two points
- `/weather`, the [weather view](weather.md)
- `/flight-setup`, the [flight setup](flight-setup.md)
- `/aircraft`, the [aircraft list](aircraft.md#aircraft-list)
- `/performance`, the [performance sheet](flight-view.md#performance-sheet) for MC,
  bugs, and the water
- `/qnh`, the [control sheet](flight-view.md#control-sheets) for the QNH
- `/flights`, the [flights](igc-log.md#flights-page)
- `/pilot`, the [pilot](pilot.md)
- `/settings`
- `/developer`, only in [developer mode](#developer-mode)
- `/about`

The Replay row opens a [replay](replay.md) and has no page.

The first card shows the current MC, bugs, and water beside each other, and the QNH
below them. The values open their control sheets.

The Main Menu also contains a quit action. It asks for confirmation, stops the
platform session, and closes the application.

On Android, the session notification also contains a quit action. It quits
without confirmation because Android usually shows notification actions only
after the pilot expands the notification. On Android 12 and later, the action
requires an unlocked device.

`/settings` is a category menu for saved settings. It links to these focused
pages:

- `/settings/language`
- `/settings/units`
- `/settings/map`
- `/settings/glide`
- `/settings/vario`
- `/settings/traffic`
- `/settings/flights`, only on Android
- `/settings/data`
- `/settings/devices`

During a replay, the row for the devices is disabled, and its pages show that they are
locked.

Each category page links back to `/settings`. The aircraft list, the Developer page,
the About page, and `/settings` link back to `/menu`. The aircraft list links back to the flight
setup instead if the flight setup opened it. Navigation links back to the
screen that opened it, the Main Menu or the Flight View. Its detail pages keep
this origin. Device creation and editing use routes below `/settings/devices`.

The back arrow of a page returns to the earlier history entry of the page that it links to. If
there is no such entry, the linked page replaces the current one. The same applies after the
pilot saves or deletes an external device. The system Back therefore does not open the left page
again. In a webview without the Navigation API, such as Android WebView before version 102, the
linked page always replaces the current one. One system Back can then show the same page again.

The root layout keeps the Flight View and map mounted while the Main Menu or a
Settings route is open. A return to the Flight View therefore keeps temporary map state.

The [performance sheet](flight-view.md#performance-sheet) changes MC, bugs, and the
water. The core publishes the three values through the separate `glidePerformance`
topic. Settings writes exclude the [values
of the day](#values-of-the-day).

MC defaults to 1.0 m/s, because 0 gives the most optimistic arrival heights. It accepts finite,
nonnegative values and remains active during navigation. In its [automatic
mode](automatic-maccready.md), Updraft changes it during the flight.

Bugs specifies the percentage of clean performance lost. Zero means clean,
and 10% means a 10% loss. Fractional percentages are accepted. Values must be
at least zero and less than 100%. Bugs defaults to zero. It adjusts the active
polar and updates netto immediately. Changing the aircraft retains the current
bugs value.

The water is a separate amount for each [tank](aircraft.md#water-ballast) of the
active configuration, from zero to the capacity of the tank. All tanks are empty by
default. Updraft adds the water to the [takeoff mass](flight-setup.md#takeoff-mass) and
updates netto immediately. A change of the aircraft can [reduce the
water](aircraft.md#water-in-the-tanks). A change of MC, bugs, or the water also
requests new waypoint arrival calculations.

QNH specifies the local sea-level pressure in hPa. It defaults to 1013 hPa, the
standard pressure without its fraction, and accepts values from 850 hPa to
1100 hPa. The [control sheet](flight-view.md#control-sheets) for the QNH changes
it. The core publishes it through the separate `qnh` topic. The
[airspace details](airspace.md#map-and-details) use it to convert flight levels
to altitudes above mean sea level.

## Values of the day

MC, bugs, the water, and the QNH are the values of the day.
Two events reset them to their defaults:

- Updraft starts 3 or more hours after it last ran.
- The pilot starts a [new flight](flight-recording.md#recording).

Nothing else resets them. They stay when a new recording starts automatically.
They also stay when the operating system suspends Updraft and resumes it later
without a restart. MC in its [automatic mode](automatic-maccready.md) is an exception, because it follows
the climbs of the flight.

The Tauri shell stores the values and the time when Updraft last ran in
`values-of-the-day.json`, beside `settings.json`. It uses the same atomic
background writes as for the [settings](#persistence). The core requests a write
after each change of a value. It also requests a write once per minute while
Updraft runs, because Android can kill the process without notice. After such a
kill, the stored time is up to one minute old.

The 3 hours use the system clock. When the stored time is in the future, the
clock moved back, and the values stay. Updraft cannot detect a clock that moved
forward.

A missing file loads the defaults. An invalid value causes a warning and loads its
default, and the other values stay. All values load their defaults if Updraft cannot
read the file, or if the stored time is invalid, because the age of the values is
then not known. The next write replaces the file.

A [replay](replay.md) starts with a copy of the values. Its changes do not reach normal
mode and are not saved.

## Ownership and updates

The core owns the active locale, display units, hillshade direction, trail
colour mode, trail length, trail drift compensation, relative altitude distance,
traffic trail mode, ownship dead reckoning, distance circles, arrival reserve, time reserve, and
external-device configuration. The `Settings` topic contains the active locale, units, hillshade
direction, trail colour mode, trail length, trail drift compensation, relative
altitude distance, traffic trail mode, ownship dead reckoning, distance circles,
arrival reserve, time reserve, and the [automatic MacCready mode](automatic-maccready.md).
The `ExternalDevices` topic publishes the separate device projection.

The frontend can show an optimistic control value while a command is pending.
The next topic remains authoritative. A rejected command clears the optimistic
value and keeps the last published setting.

During a [replay](replay.md), a setting change applies to the replay and to normal mode. The
automatic MacCready mode is an exception, because it belongs to the flight.

An equal setting change is a no-op. A successful change publishes the updated
topic and requests persistence of the complete snapshot.

## Persistence

The Tauri shell stores `settings.json` in the application configuration
directory. The file contains the locale, unit selections, hillshade direction,
trail colour mode, trail length, trail drift compensation, relative altitude
distance, traffic trail mode, ownship dead reckoning, distance circles, arrival
reserve, time reserve, automatic MacCready mode, and external-device configuration.

A missing file loads defaults and remains absent until a setting changes. A file
that Updraft cannot read, or that is not valid JSON, produces a warning and loads
defaults.

Missing and invalid values load their defaults, and all other values stay. A
stored Bluetooth device without a service UUID uses the standard SPP UUID.
Updraft leaves out an external device with an invalid value, because the device
could otherwise connect to a wrong address or service.

Each invalid value produces a warning. The app shows no message. Updraft does not
change the file during the load and keeps no copy of it. The next write removes
the invalid values permanently.

Writes use a background FIFO writer. Each write creates a temporary file in the
same directory and replaces `settings.json`. A write failure produces a
warning. It does not roll back the active core setting.

## Language

The stored locale is optional. Updraft currently accepts `en` and `de`. The
frontend uses the stored value when present. Otherwise, it uses the locale that
the localization runtime resolves.

The frontend also reports the resolved locale to the core when it loads. The core
uses it for the texts of an [IGC file](igc-log.md#task) while no locale is stored.

Changing the locale updates the core setting. The frontend applies the new
locale from the published topic.

## Display units

Unit settings are independent selections for:

- altitude: metres or feet
- distance: kilometres, miles, or nautical miles
- horizontal speed: kilometres per hour, knots, or miles per hour
- vertical speed: metres per second, knots, or feet per minute
- mass: kilograms or pounds
- wing loading: kg/m² or lb/ft². This selection also sets the unit of the wing
  area, m² or ft².
- volume: litres or US gallons. The [water tanks](aircraft.md#water-ballast) of an
  aircraft, the water in them, and the [fuel](aircraft.md#engine) use it.
- center of gravity: millimetres or inches. All [arms](../../CONTEXT.md) and the limits of
  the [center of gravity](aircraft.md#center-of-gravity) use it.

The core and protocol retain canonical SI values. Frontend presentation code
converts and formats values with the active unit settings.

## Map settings

The Map page selects the hillshade lighting direction. Fixed is the default. It
uses MapLibre's conventional viewport-relative direction of 335 degrees. Wind
direction uses the reported meteorological direction as a map-relative light
source. Sun direction uses the calculated solar azimuth at the ownship position
as a map-relative light source. Wind and sun modes continue to use stale data.
They use the fixed direction when their selected data is unavailable.

The selection is saved across restarts. A settings file without this field uses
the fixed default. A pending command disables the control. Failure restores the
published value and shows an error.

The Map page also selects the trail colour: Fixed colour, Altitude, AGL, Vario,
Netto, or Relative vario. Relative vario is the default. Vario, netto, and
relative vario use one fixed scale from -5 m/s to +5 m/s, with zero at the
centre. Values outside the scale use the end colours. Altitude uses the MSL
altitude that the altitude infobox shows, on a scale from 0 m to the maximum
altitude of the flight recording. AGL uses a scale from 0 m to the maximum AGL
altitude of the recording. A new maximum changes the colours of the older
segments. Vario uses the vertical speed of a sample without a vario, as the
Vario infobox does. Netto and relative vario use Estimated netto and Estimated
relative vario in the same way. A segment without a value for the selected mode is grey. A change
recolours the whole trail. The selection is saved across restarts, and a
settings file without this field uses the default.

In each mode, the parts of the trail with a running [engine](flight-state.md) have a dark
outline instead of a white one. They keep the colours of the mode, so the pilot can compare a
climb with the engine to a climb without it. From zoom 10, an engine icon marks the start of
each engine run and a small ring marks its stop. A tap on one of them opens the
[map inspector](map-inspector.md#results) with the engine run. The outline shows only confirmed engine
runs. It therefore appears about 30 s after the start of the engine noise and then also on the
older segments. After the engine stops, it continues for about 8 s and then goes back to the
stop. An unknown engine state has no outline. When the active aircraft has
[no engine](aircraft.md#engine), the trail shows no engine runs. This also applies to the
example aircraft of a new installation. An engine run that the pilot
[removed](map-inspector.md#engine-run-details) has no outline and no markers.

The Map page also sets the trail length in whole minutes from 0 to 1440. The
presets are Off, 15 min, 60 min, 3 h, 5 h, and 10 h. The default is 60 min.
Off, or 0 min, turns the trail off. The length counts back from the UTC of the
newest sample. A shorter length removes the older segments. A longer length
reads the trail again from the flight recording. The control rejects other
values. A pending command disables the control. Failure restores the published
value and shows an error. The length is saved across restarts, and a settings
file without this field uses the default.

Trail drift compensation moves each trail point downwind by its age multiplied
by the current wind estimate. A thermal then shows as a column relative to the
air mass. The age counts back from the UTC of the newest sample. A stale wind
estimate is used. Without a wind estimate, the trail has no drift. The trail
keeps its wind until the estimate changes by more than 0.5 m/s. The Map page
turns drift compensation on or off. It is off by default. A pending command
disables the control. Failure restores the published value and shows an error.
The selection is saved across restarts, and a settings file without this field
uses the default.

Ownship dead reckoning moves the ownship symbol between GPS fixes. See
[Flight View](flight-view.md#ownship-dead-reckoning). The Map page turns it on
or off. It is on by default. A pending command disables the control. Failure
restores the published value and shows an error. The selection is saved across
restarts, and a settings file without this field uses the default.

The [distance circles](flight-view.md#distance-circles) show the distance from the
ownship on the map, also in the [weather view](weather.md#distance-circles). The Map page
turns them on or off. They are on by default, because the map has no other scale. A
pending command disables the control. Failure restores the published value and shows an
error. The selection is saved across restarts, and a settings file without this field
uses the default.

"Load weather images in the background" keeps recent satellite images and
rain for the weather view. See [Background loading](weather.md#background-loading). The Map page turns
it on or off. It is on by default. A pending command disables the control.
Failure restores the published value and shows an error. The selection is saved
across restarts, and a settings file without this field uses the default.

## Glide settings

The Glide page sets the arrival reserve and the time reserve. The polar comes from the active
[aircraft](aircraft.md#polar).

The arrival reserve defaults to 200 m and is saved across restarts. The control
uses the selected altitude unit. It displays whole units and accepts fractional
values. Opening the page does not change the stored precision. The core stores
metres and accepts only finite, nonnegative values. A settings file without a
reserve uses the default.
Aircraft and arrival reserve changes request new waypoint arrival calculations.

The time reserve is the time after the minimum time at which the [time plan](tasks.md#time-plan) of an AAT ends. It
defaults to 8 minutes and accepts 0 to 30 whole minutes. It is saved across restarts, and a settings file without this
field uses the default. A change moves the automatic [targets](tasks.md#targets) of the areas at once, also in
flight. With a MacCready value of 0, the time reserve has no effect.

## Climb averaging

The persisted climb averaging method defaults to a smoothed 20-second average.
This method smooths height with a 5-second time constant before averaging.
The alternatives are normalized EMA with a 10-second time constant and
20-second and 30-second averages. Missing stored values use the default. The map updates its labels when the setting changes,
using estimates already collected by the core. The Vario page selects the method
with four radio options. A pending command disables the control. A failed command
restores the authoritative setting and shows an error. The setting is shared with
future ownship climb display.

Energy compensation is a separate shared setting. It defaults to enabled and
applies to all four methods. Disabled compensation uses altitude changes only.
Changing the setting clears existing climb estimates and restarts their histories.
The Vario page offers enabled and disabled options with command error feedback.

The Vario page also turns the [audio vario](audio-vario.md) on or off.

## Traffic settings

The Traffic page sets the distance up to which the map labels of traffic show
the relative altitude. See [Traffic](traffic.md#map-presentation). The slider
goes from 0 to 1000 in the selected distance unit. Its steps are round numbers
on a logarithmic scale. The default is 10 km. A distance between two steps, such
as the default in nautical miles, shows its exact value and the nearest slider
position. The page shows the new value while the pilot moves the slider, and
saves it on release. Failure restores the published value and shows an error.
The core stores meters and accepts up to 1000 nm. The distance is saved across
restarts, and a settings file without this field uses the default.

The Traffic page also selects the trails behind traffic targets: Climb and sink, One
colour, or Off. Climb and sink is the default. A pending command disables the
control. Failure restores the published value and shows an error. The selection is
saved across restarts, and a settings file without this field uses the default. See
[Traffic](traffic.md#trails).

The Traffic page offers enabled and disabled options for WeGlide Live traffic. It defaults to
enabled, because it shows gliders that FLARM cannot receive. It is saved across
restarts, and a settings file without this field enables it. The core removes all WeGlide Live
targets, and all WeGlide Live names from the traffic, when the pilot disables it. The traffic
details then also show no [data from WeGlide](traffic.md#data-from-weglide). A pending command
disables the control. Failure restores the published value and shows an error. See
[Traffic](traffic.md#weglide-live-reports).

The Traffic page also offers enabled and disabled options for experimental FLARM
position correction. It defaults to enabled and is saved across restarts.
Existing settings files enable it when the field is absent. A pending command
disables the control. Failure restores the published value and shows an error.
See [Traffic](traffic.md) for the reference model and fallback behavior.

## Flights settings

Only Android has the Flights page. "Measure engine noise" turns the
[engine noise level](igc-log.md#engine-noise-level) of the microphone on or off. The
IGC files contain this level, and the [detection of engine runs](flight-state.md#detection)
uses it while no external device supplies one. The measurement is on by default for all
pilots, also when the active aircraft has no engine. Off also stops the microphone,
except while a debug recording records microphone audio.

At the app start, Updraft asks for access to the microphone if the measurement is
on and the access is missing. It also asks when the pilot turns the measurement on.
The setting stays on after a refusal. The page then says that the pilot must allow
the microphone in the Android settings. The measurement starts when the pilot returns
to the app after that.

A pending command disables the control. Failure restores the published value and shows
an error. The selection is saved across restarts, and a settings file without this
field uses the default.

## Installed data

The Data page lists imported files in Airspace and Waypoints groups and installed
basemap and terrain files in Basemap and Terrain groups. The group order is
Airspace, Waypoints, Basemap, then Terrain. Empty groups are hidden. Display names
are sorted alphabetically within each group. Basemaps and terrain use country/region names
and show download date and installed size. Rows omit source prefixes.
Active imported files show feature counts and waypoint warning counts. Disabled files show their disabled state.
Unavailable imported files show a read, parse, or geometry error.
The page updates when source status changes. Source catalogs and their status
are separate from the settings snapshot.

Select a file to open its details. The dialog shows source type, activation
status, feature count, and current errors or waypoint warnings. Close, Escape,
Back, and a tap outside dismiss the dialog. Back keeps the library open.

Basemap and terrain details show an Enabled control and a load error when an enabled file
is unavailable. They also show source, installed size, and download time.
Available updates add Update. Unavailable catalogued files offer Download
again.
The app maintains basemap and terrain status across navigation.
Loading and subscription failure messages are distinct from an empty inventory.

The Enabled control changes immediately and stays interactive while saving.
Activation changes run sequentially and continue after leaving Settings. The
latest choice stays visible until the command and its source status arrive.
A failed final change returns to the confirmed state and shows an error in
the library and file details. An enabled file can have a parsing error.
Disabling hides its counts and diagnostics until it is enabled again.
Basemap activation and removal refresh tiles without changing the map position or zoom.
Terrain activation and removal refresh tiles, metadata, and credits together.
Each operation rechecks tile-size compatibility across enabled files and
preserves the map camera.

Remove from device closes the details and opens a confirmation. Cancel returns
to the library. A removal failure stays in the confirmation with an error and
allows another attempt. Removal is unavailable while an activation change is pending.

Add data opens the country download catalog. Country pages separate Basemap and
Terrain selections. Both use one shared download queue. Import custom file opens a
single-file picker for OpenAir (`.txt`), CUP (`.cup`), and CUPX (`.cupx`) files from that catalog.
The action appears in the footer through 544px and in the header above it.
The library confirms replacement of an existing filename in the same dataset
type. Cancel keeps the installed file. Import enables the selected file even
when parsing fails. The library shows parsing errors in the row and details.
A new selection replaces one that still waits for its file. On Android, this
happens after the pilot swipes the app away while the file picker is open.

After import, the library scrolls only as far as needed to reveal the file.
It stays open and does not open details automatically. A visible file does not
change the scroll position. Read failures do not replace installed files.

The Settings Data row shows the available basemap and terrain update count. The library reports
failed checks with the last successful check time and Retry. Available updates
have a notice that opens Updates. Both views share file rows and transfer
controls. Update all skips active and queued files. See [Basemap](basemap.md)
for catalog, installation, cancellation, and update behavior.

## Developer mode

Developer mode shows the tools for developers and beta testers. It is available in all
builds and on all platforms.

In debug and [nightly builds](../development/android.md#nightly-release), developer mode is
always on. These builds ignore the saved selection, and save it as on with the next change of
a setting.

In release builds, it is off by default, so that the tools stay out of the way of other
pilots. The selection is saved across restarts, and a settings file without this field uses
the default.

In a release build, seven taps on the build time row of the [About page](#about) turn on
developer mode. The page then confirms this and shows a link to the Developer page. Nothing
on the page tells the pilot about the taps. The count starts again each time the page opens
and after a failed change, which shows an error. In developer mode, the taps have no effect.

In developer mode, the Main Menu shows a Developer row, which opens the page `/developer`.
In release builds, the button **Disable developer mode** at the bottom of this page turns
developer mode off, and Updraft then returns to the Main Menu. Other builds do not show the
button.

The first card of the page links to the [log files](#log-files) and to the
[debug recordings](#debug-recordings), so that both are on the first screen of a phone.

The page has switches for the [debug panel](flight-view.md#debug-panel) and for the
[map options](#map-options). They are off by default, and their values are saved across
restarts. While developer mode is off, these switches have no effect. They keep their
values and apply again after the next unlock.

A pending command disables its switch or button. Failure keeps the saved value and shows an
error.

### Map options

The map options do not need the debug panel. They also apply in the
[weather view](weather.md).

- **Tile boundaries:** The map outlines the tiles of one source and shows their tile IDs.
  This is normally the base map.
- **Hit areas of traffic and waypoints:** The map shows the circle around each traffic
  target and each waypoint within which a tap finds it. Below zoom 6, the map shows no
  waypoints, and thus no circles for them. The weather view shows no traffic and no
  waypoints, so this option has no effect there.
- **Label collision boxes:** The map outlines the space that each label and icon needs. The
  outline is blue for a shown label and red for a label that the map hides because of a
  collision. A label along a line, such as a river name, has circles instead of a box.
- **Map padding:** Lines mark the left, right, and bottom padding of the map, and a cross
  marks the center of the area between them. A sheet that covers a part of the map sets the
  padding, so that the map uses only the visible area. Without padding, the lines are at
  the edges of the map. There is no line at the top, because the top padding is always zero.
- **Overdraw:** The more often the map draws a pixel in one frame, the brighter the pixel
  is. The page warns that this hides the normal map colours. The ownship symbol is also
  almost invisible.
- **Continuous redraw:** The map draws frame after frame, also when nothing changes. The
  page warns that this uses more battery.

### WeGlide Live traffic

A map without WeGlide Live traffic can have many causes. The section **WeGlide Live traffic** shows
whether the [requests](traffic.md#requests-for-weglide-live-reports) are the cause:

- **State:** The requests are paused, wait for a response, work, or fail. For a pause, the
  page shows the first reason that applies: WeGlide Live traffic is turned off, no network is
  available, or the app knows no area. After a pause, the page shows that the app waits for a
  response, because an earlier success does not prove that the requests work again.
- **Last response:** The age of the last success. It stays visible during a pause and during
  failures.
- **Reports:** The number of usable reports in the last success. Zero normally means
  that no glider is in the requested area.
- **Error:** The error text while the requests fail. The text is in English and does not
  contain the URL, because the URL shows the approximate position of the aircraft.

A request cycle has one request for each [box](traffic.md#requests-for-weglide-live-reports), so one
or two. The page shows one combined state. A cycle fails if one of its requests fails, and the page
shows the first error. The number of reports is the sum of its requests.

### Log files

Updraft writes one log file for each UTC day and keeps at most seven files. Each start of the
app writes a line with the version and the commit of the app. On Android, the line also
has the model and the Android version of the phone.

A crash of the Rust code (panic) is in the log file with its reason, its place in the source
code, and a backtrace. This also applies when the app continues after it. In release builds, the
backtrace has no line numbers. A panic before Updraft opens the log file is only in the system
log.

Errors and warnings of the frontend are in the log file, each on one line. This covers all
`console.error()` and `console.warn()` messages, uncaught errors, and unhandled promise
rejections, also those of libraries. Only the console messages of web workers, such as the
workers of MapLibre, are not in the file. An error object has its stack trace. The names and
positions in it belong to the minified code, so a source map of the same commit is necessary to
find the place in the source code. There is no limit for errors that repeat. An error before
the frontend starts its error handling, for example in a broken bundle, is not in the file.

The page `/log-files` shows one row for each file, newest first, with the day, the date, and
the size. The day and the date are in UTC, because a new file starts at 00:00 UTC. A note
gives this time in local time.

A tap on a row shares the file of that day. On Android, it opens the share sheet. On desktop,
it shows the file in its folder. The file of the current day is also available, although
Updraft still writes to it.

A log file can contain the connection settings of devices and the approximate position of the
aircraft. Updraft does not remove them, and the page shows no warning, because a tester sends
the file directly to the maintainer.

The page has no delete action, because Updraft deletes old files itself. It links back to the
Developer page.

### Debug recordings

The page `/debug-recordings` records the data from devices and sensors, and manages the
files. It links back to the Developer page.

On Android, Updraft moves each closed recording with all its microphone audio to the folder `debug` in the
[public folder](../development/android.md#public-folder). It does this in the background, and at each app
start also for the recordings that are still private. Other apps, the user, and a computer can then read,
change, and delete the files. The page lists the recordings of both folders. While Updraft moves a recording,
Share and Delete show an error. Delete removes a recording from both folders, except public files that have
other content than the private ones.

When Updraft cannot start or write a debug recording, for example because the storage is full,
it tries again with a new file every 30 s. The new file also starts a new segment of the
microphone audio if its choice is On. With Auto, the next engine noise starts a segment. The data
from the time between is lost. The page shows the error until an attempt succeeds or the
recording goes off. No other page shows a warning.

While developer mode is off, no debug recording runs, even if its switch is on. Updraft
closes the current debug recording when the mode goes off. The switch for the debug
recording and the choice for its [microphone audio](../development/android.md#microphone-audio-in-debug-recordings)
keep their values. The next unlock therefore starts a new debug recording if its switch is
on, with the same choice for the microphone audio.

While developer mode is off, this page, the Log files page, and the Developer page open the
Main Menu instead. The system Back can otherwise return to them after the mode went off.

## About

The About page shows the source repository, build commit, build time, and the
attributions reported by the active map style. Attribution text is rendered as
text and links. The page does not render source-provided HTML. In release builds, taps on
the build time turn on [developer mode](#developer-mode).

## Planned settings

The current settings model does not include named pilot, device, or display
profiles. It also does not include a persisted theme or map-orientation
selection. These functions remain product-scope items until they have an
accepted focused design.
