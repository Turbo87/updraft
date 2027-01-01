# Application Architecture

Updraft is a native Tauri application. A deterministic Rust core owns shared
flight state and decisions. The Tauri shell owns I/O and platform integration.
The Svelte frontend owns presentation.

This document describes the current architecture. [GitHub
issues](https://github.com/Turbo87/updraft/issues) describe planned changes.

## System boundary

The application has three main parts:

- `updraft_core` owns deterministic state transitions and domain decisions.
- `updraft_tauri` owns the core driver, transport workers, persistence, native
  plugins, and frontend integration.
- `frontend` renders state and sends user actions through an `UpdraftClient`.

Supporting Rust crates own parsers, units, geometry, airspace data, replay
tools, and other reusable domain functions. They do not depend on Tauri.

`updraft_igc_signature` owns the format of signed IGC files and all rules for their verification. Its
command-line tool checks a file without the app. The app uses the same rules for its keys and before it
stores a signed file.

`updraft_igc_dll` is the 32-bit Windows DLL `IGC-XUP.DLL`. IGC Shell and similar programs load it to
verify a file. It uses the rules of `updraft_igc_signature` and adds no rules of its own. A file
next to the DLL can replace the built-in list of revoked keys.

`updraft_audio_vario` calculates the samples of the [audio vario](product/audio-vario.md) and uses no
audio device. A thread of the shell opens the audio output with `cpal`. The audio callback runs on a
thread of the audio system. It reads the climb from an atomic value and must not wait for a lock.

`updraft_engine_noise` calculates the engine noise level from blocks of microphone samples. It uses no
microphone, thread, or clock. On Android, the shell gives it the sound that the plugin sends, and passes
the levels to the core.

Updraft does not use an HTTP server in its current application path. Remote
clients and multiple displays are deferred. They must not shape the current
architecture without a concrete requirement.

## Core

`updraft_core::Core` is a deterministic state machine. It does not perform I/O,
read a system clock, create threads, or depend on Tauri or Tokio.

The shell applies one typed `Input` at a shell-supplied monotonic `Timestamp`.
Each input declares its response type. `Core::apply()` returns that response and
a list of `Effect` values.

Effects request external work, such as publishing a topic, opening a transport,
or saving data. The shell matches effects exhaustively. Pure calculations stay in
the core.

The core owns the flight recording rules. It keeps the UTC of the first and the
last sample and emits one record effect for each new fix of the selected source.
It also keeps the shell UTC of the last sample, which it derives from the
`UtcTick` input. The core owns the open flight boundary question. The
`flightBoundaryQuestion` topic publishes it, and the `start_new_flight` and
`continue_flight` commands answer it. The Main Menu New flight action also
uses `start_new_flight`. The core does not persist the question.
For each record effect, the driver looks up the terrain elevation at the position
of the sample. The shell stores the sample in `state.sqlite` in the app data
directory, with this elevation and the shell UTC of the record effect. Before the
next input, the driver returns the sample with the same elevation to the core as a
`RecordedSample` input. The core therefore derives the same values live and after a
restart. The `trail` topic then publishes the new sample, the UTC of the first
sample, and the maximum MSL and AGL altitudes of the recording. At startup, the shell
reads all samples and their terrain elevations before any transport starts. The driver
applies them, the stored shell UTC of the last sample, and
the current shell UTC as one `RestoreRecording` input before `Start`. The core
discards a recording when the shell stored its last sample more than 3 hours
before the current shell UTC. The fix UTC does not affect this rule. Otherwise it continues the recording rules from the last
sample, calculates the maximum altitudes again from all samples, and seeds the
wind estimate from its wind. It keeps the UTC and the
position of each sample. The stored tasks arrive later, and the core then derives task progress
from these samples and the actions of the pilot in the task file. Restore emits no
per-sample effects. See [Flight recording](product/flight-recording.md).

The core folds the same completed samples into the flight state. Live operation,
`RestoreRecording`, and a replay use the same fold, so the recording stores no
flight state. The `flightState` topic publishes each change. The `trailEngineRuns` topic
publishes the list of all confirmed engine runs for the trail, also of the removed ones, with the
altitudes at the start and the stop. The frontend cannot always read them from the trail, because a
short trail can start later than the engine run. The list is separate from the samples, because the
core confirms an engine run after it published its first samples. Each run also shows whether it is a
part of a self-launch, and whether it started in the present free flight. The frontend
[asks the pilot](product/flight-view.md#detected-engine-run) about a new run in free flight. It does not
save an answer, because a run counts until the pilot removes it.

`SetEngineRunRemoved` removes an engine run or brings it back. The core identifies the run by the UTC of
its first sample, because the detection gives the same start after a restart and after a seek of a
replay. The detection itself does not change. The core leaves the removed runs out of the
`GetScoredFlight` response and publishes their starts as the `removedEngineRuns` topic, so the frontend
can leave them out of the trail. The shell stores the starts in `state.sqlite` and returns them in
`RestoreRecording`.

The core also owns the rules and the text of the [IGC log](product/igc-log.md). On desktop, its logger
uses the GPS sentences and the pressure altitude of the selected sources. On Android, it uses only the
fixes of the internal GNSS, before the core converts their altitude to MSL, the pressure of the
internal barometer, and the engine noise level of the microphone. No other part of the core uses this
pressure. The samples of the flight recording contain this noise level only while no external device
supplies one. The logger has a second takeoff and landing detection of its own, and it does not read the
flight recording. It emits the text of the files as effects.

The driver of normal mode enables the logger with the `EnableIgcLog` input. All other cores have no
logger, so the data of a replay cannot reach a file. After a restart, this input also contains the last
file when it has no end or when the pilot stopped it. The logger passes the fixes of the file through its
detection again, so no other state is stored.

The circling detection and the circling wind of the sensor fusion are separate,
because the wind uses the live ground velocity, which the samples do not contain. The
figure-eight detection uses the turns of the circling detection. See
[Flight state](product/flight-state.md).

The shell calculates the contest routes and scores on its own thread, because a
calculation can take seconds. `ContestScorer` in `updraft_core` owns the
calculation and uses the `aeroscore` crate. The thread gets the restored samples
at startup and then each recording effect. It returns each result as a
`ContestCalculated` input with the UTC of the first sample. The core ignores the
result of another recording. It publishes the `contest` topic, which has no
result until the first calculation for a recording is complete. Before each
calculation, the thread gets the start of the score, the takeoff, and the engine
runs with a `GetScoredFlight` query, and the glide values for the way home with a
`GetGlideSnapshot` query. The thread does not detect the takeoff, the release, or
an engine run itself, so the scores and the `flightState` topic use the same values. A change of
the removed engine runs starts a new calculation. See [Contest scores](product/contest-scores.md).

The core owns one record for each radio ID with the data that the pilot saved for this aircraft,
such as the color of a [buddy](product/traffic.md#buddies) and the
[entered values](product/traffic.md#entered-values). The `trafficRecords` topic publishes
all records, also for aircraft that are not in the traffic, and the shell saves them in one file.

The core owns the selected goto target and ordered pinned targets. It emits
guidance for both. The shell saves target choices and restores them at startup.
It supplies offline
terrain samples for map targets, for the free points of the task, and for the target in the next area of an AAT.
Traffic targets retain their latest reports
in memory after traffic-list expiry. Only traffic IDs are saved. Pins and the
primary target use separate storage files.
The core also owns the ordered tasks. One of them is open, and only this one has progress. The `task`
topic has the open task, and the `otherTasks` topic has all other ones. Primary navigation
can refer to the task without copying its current point. The core publishes the observation zones of the
rule set by the role of a point. A point can also have a zone of its own. The core and the frontend both
select the zone of each point and calculate its direction. The core needs them for the progress. The frontend
has its own calculation, because the zones follow a drag before the core knows the new place. The tests of both
use the same reference values. The `updraft_obs_zone` crate detects how a track enters, leaves, or crosses a
zone, and has no knowledge of tasks. The `detectedStart` topic publishes the start that the pilot can accept
or ignore. The core decides when the app asks, because this depends on the flight state and on the primary
target. The `taskValues` topic publishes the places of the
[route in flight](product/tasks.md#route-in-flight) of an AAT for the map, and which of them are
[manual targets](product/tasks.md#manual-targets). The task also has the stored targets, but one outside of its area has
no effect. It also publishes the distances, the arrival height at the finish, the predicted finish, the last start, how much the
glider was above the limits of the start and below the minimum finish height, the speeds, and the time since the start
for the [task panel](product/tasks.md#task-panel). It is separate from the `task` topic, because each change of that topic saves files, and the remaining distance changes with each position. The frontend
calculates the time left, the required speed, and the difference of the predicted finish from the minimum time of an AAT from these values and from the rules in the `task`
topic. The same formula also gives the speeds for the distance range, which only the frontend calculates. The frontend
also decides when it shows a message for a [reached point](product/flight-view.md#reached-point).
It compares each `task` topic with the one before it, except after a seek and a change of the mode, which send all
topics together. The core sends the `taskValues` topic before the `task` topic of the same change, because the message
for the finish shows values of the finish, such as the speed. For the same reason, it sends the `detectedStart` topic
after the `taskValues` topic, which has the problems of this start. The shell creates the ID of each task. It saves all tasks in one file,
with the actions of the pilot and the targets that the pilot moved, but without the progress and the next point, because the core derives them.
See [ADR 0013](adr/0013-the-task-file-stores-the-actions-of-the-pilot.md). A shell worker saves them and the
primary target when the task changes, because the core clears the primary target at the
finish without a command.

The `preview_target` command returns the values of the `taskValues` and `navigation` topics for the
[target](product/tasks.md#targets) of an area at another place, without a change of the task. The core calculates this,
because the other targets need the complete time plan. The shell adds the terrain elevation at the target, which the
arrival height needs. `MovedTarget` in the frontend asks for these values during a drag of the target, and again after
each change of the published values. `NavigationStore` shows them in place of the published values. After the drop, they
stay until the core publishes the new target.

The core derives from the flight state when the glider takes off, and then keeps a copy of the open task. The
`task` topic also has this copy, so the shell saves it without a command. The shell sends the stored tasks after
the flight recording, because the core uses the stored copy only when the restored recording ends in
flight.

See [Goto navigation](product/navigation.md),
[Pinned targets](product/pinned-targets.md), and [Ordered tasks](product/tasks.md).

The shell sends a `UtcTick` input with the current UTC instant at a fixed
interval. The core advances complete GPS UTC values with the supplied monotonic
timestamp. Scenario tests supply exact time values. The core does not read a
clock or depend on test sleeps.

## Driver and shell

One driver thread owns the mutable core. It also owns the subscriber list and
active transport workers. Terrain lookups and slow work in the async runtime
therefore do not delay each other. Inputs enter through a typed `DriverHandle`.

The driver applies inputs in order. It dispatches every returned effect and looks
up the terrain elevation at new positions before it completes the input response.
A new subscriber immediately receives the current value of every topic.

The topic router is the only sender of topics to the webview. Its first message to a page
has the current value of every topic, and the frontend applies them in one update. A page gets the
same message after a seek of a replay. The
driver adds the topics to its queue and never waits for the webview. The router thread
sends them in order and discards the waiting topics of a page or a mode that another one
has replaced.
See [ADR 0008](adr/0008-drivers-publish-to-the-webview-through-one-router.md).

A [replay](product/replay.md) has a second driver with its own core, as
[ADR 0011](adr/0011-replay-and-demo-mode-run-in-a-second-core.md) describes. `CopySetup`
returns this core with the setup of normal mode and without flight data. `Player` replaces
the device clock and supplies the recorded data of one or more devices. It moves the
[mode clock](adr/0009-each-mode-has-its-own-clock.md) in steps that depend only on the
file. `updraft_replay` reads IGC and NMEA files, and `updraft_debug_recording` reads the
packets of debug recordings. The shell converts both to a `Timeline`. The webview confirms
each clock of the `replay` topic, and the mode clock waits when it is too far ahead.

A seek applies the skipped steps without a wait. The driver sends no other topics to the webview
in this time, and then the full state in one message. Inputs wait until the end of the seek, and a
new seek replaces the running one. To go back, the driver replaces its core and plays the file again
from the start. The new core comes from a second core, which receives each input of the pilot and no
data of the file. `RestartWithSetup` returns it. When the terrain files change in the meantime, the
driver starts again, because one result must not use two versions of the terrain. At the end of the
seek, `RestoreTaskActions` gives the new core the actions of the pilot in the task from the
replaced core, and the new core drops the later ones.

The callbacks of this driver save nothing. It has its own terrain reader and its own
contest thread, and its trail exists only in memory.

`Modes` owns both drivers. A switch starts a new topic stream, whose first message has the
full state and the ID of the mode. Each command declares the modes that it reaches:

- `CommandMode` is the mode that the pilot saw. The app saves changes of the task and the
  targets only for normal mode.
- `SharedSetup` applies a change to all modes. No replay can start during such a change.
- `NormalMode` rejects the command during a replay.

The shell owns work that crosses a process or platform boundary. This includes:

- TCP and Android Bluetooth SPP connections
- Android foreground execution, internal GNSS, internal barometer, and microphone
- application settings, aircraft, traffic-record, and airspace-source storage
- native file selection
- Tauri commands and channels
- custom resource responses

Airspace and waypoint storage share encoded source-file paths, atomic file
replacement, removal, and directory traversal. Their loaders own format parsing,
catalog errors, and the policy for unreadable source directories.
Storage changes precede catalog publication. A publication failure reports an
error and retains the disk change. Restart reloads the stored files.

The shell stores the IGC logs as files, and not in `state.sqlite`. The driver only adds the text to a
queue, and a thread of its own writes the files. This thread selects the flight number with a
function of the core when it creates a file, because a second app instance can write to the same folder.
It locks the open file, so another instance does not continue it at startup and does not delete it.
The thread also publishes the takeoff of the open log and the last write error. This status and the list of the
files do not depend on the mode, so the webview also gets them during a replay. The core does not know the
names of the files or the write errors.

On Android, another thread owns the [signatures](product/igc-log.md#signature) and their keys, because the
phone can need about 20 s to create a key. It keeps a key ready and shares it with the thread that writes
the files, which only takes it. The core writes the ID of the key into the file, so the shell finds the key
again after a restart. The writer thread closes a complete file and passes its path to the other thread,
which replaces the file atomically. An error there is not a write error. The thread adds the reason for a
missing key to the status of the IGC log, and sends the status after each signature, so that the webview
loads the list again. The plugin only creates, uses, lists, and deletes keys. All rules are in Rust, so the
tests run without a phone. See [ADR 0012](adr/0012-each-igc-file-has-its-own-hardware-key.md).

On Android, the finished IGC logs and debug recordings move to the
[public folder](development/android.md#public-folder). The `public_folder` module of the shell owns the rules for a
move, a deletion, and a read there. One more thread for each kind of file does the moves, because this storage can be
slow. The thread for the signatures tells the one for the IGC logs when a signature is settled. The thread that writes
the IGC logs never waits for the public folder. For the flight number, it uses the names that another thread read
last. The plugin supplies the path of the folder and its entry in the system file picker.

Transport workers send bytes and connection state back through the driver.
The core decides which configured transports should be active. The shell owns
connection attempts, cancellation, retries, and platform APIs.

## Frontend protocol

The frontend uses one `UpdraftClient` interface. The production implementation
uses concrete Tauri commands. Browser tests and Storybook use a fake client.
The fake client does not copy core rules for navigation, pinned targets,
recent targets, tasks, settings, aircraft, traffic records, glide performance, QNH, and
external devices. It also does not copy the shell rules for airspace and waypoint files.
It records these commands, and tests emit the resulting topics.
Components do not import a client implementation directly.
Only the error log of the page calls its Tauri command without the client, because it starts before
the client exists.

`TaskEditor` keeps a copy of the task points and rules with the changes of the pilot, until the core publishes
them. Each command contains the complete points and rules. The editor therefore sends the next command only
after the core has replied to the last one and published its result. A drag in the list of the points
is a preview in `TaskEditor`, and only the drop sends a command.

`TaskEditor` also has the undo steps, and the core does not know them. Each step has the complete points and
rules, so an undo is a normal command with the earlier rules and the earlier points with their old IDs.
Normal mode and each replay have their own steps. The steps end when the pilot opens another task, a new
one, or a copy, or removes the open task. This waits until the core has all earlier changes, and
`TaskEditor` then shows the old task and ignores further changes until the core publishes the other one.
After a rejected command, the steps are those from after the last command that the core accepted. A new name
of a task, the removal of another task, and the undo of a removal wait in the same queue, but they are no
steps. The core keeps the removed tasks for this undo until the app stops, but the task file does not have
them.

Each command that uses the core names the mode that the pilot saw. The shell
rejects a command for a mode that has ended.

Commands report completion or return a typed response. Shared state changes
arrive only through topics. Most topics contain a complete snapshot. The
traffic topic sends one onboarding snapshot and then sends deltas. The trail
topic sends only the newest sample of the flight recording.

Rust protocol types generate committed TypeScript types. Tests verify their
serialized forms. A protocol change must update the Rust type, its serialization
coverage, and the generated TypeScript output together.

## Resources

Topics do not carry large datasets. The Tauri shell registers the `updraft://`
scheme for data that MapLibre or another frontend consumer reads by URL.

The current airspace resource uses
`updraft://localhost/airspace.geojson`. The URL contains a generation value when
the frontend must reload a replaced dataset. The browser test client uses its
own deterministic data path.

The trail resource `updraft://localhost/trail.json?since=<utc>&mode=<id>` serves
the flight recording samples of a mode with a UTC at or after `since` in Unix
milliseconds. The shell reads the samples of normal mode from `state.sqlite` and
does not query the core. It
calculates the AGL altitude with the rule of the `trail` topic, from the terrain
elevation that it stored with each sample. The frontend fetches the resource
when the `recordingStart` of the topic differs from the trail that it shows, and
after each change of the mode.
It buffers the topic samples during the fetch and merges them with the resource
by UTC. The browser test client serves the samples that a test supplies.

The replay profile resource `updraft://localhost/replay-profile.json?mode=<id>` serves
the times, the altitudes, and the engine runs of a complete replay file for the altitude
graph. The shell calculates it once when the file opens. For the engine runs, it plays the
file in a temporary core, so the detection is the same as for the trail. Each engine run has the same
ID as in the `removedEngineRuns` topic, so the graph can leave out the removed runs. The resource has
at most 1,201 altitudes, so the length of the flight has little effect on its size.

The waypoint image resource `updraft://localhost/waypoint-images/<id>/<index>?size=<pixels>` serves
an image from a stored CUPX file. `<id>` is the waypoint ID of the GeoJSON, and `<index>` is the
position of the image in the waypoint, counted from 0. The shell scales an image down when its width
or height is above `size`. Without a query, it serves the original. An ID of an earlier catalog
generation gives the status 404.

Resource projection and serialization run outside the driver thread. The
core can own an immutable canonical dataset when domain queries need it. The
shell owns platform storage and the frontend-specific resource representation.

### Installed and downloaded data

The shell owns the files that the app downloads, and their storage, requests, and retries:

- `enroute` owns the catalog of the [basemaps](product/basemap.md) and the
  [terrain](product/terrain.md), one FIFO download queue for both, and their files.
  `data_download` installs the downloads.
- `basemap` serves vector tiles from MBTiles files under `updraft://localhost/basemap/`. For the
  low zoom levels, it reads the embedded [world map](product/basemap.md#world-map).
- `terrain` serves elevation tiles under `updraft://localhost/terrain/`, and MapLibre
  decodes them. The synchronous `updraft_terrain` crate owns file access, validation,
  numeric sampling, and the cache of decoded tiles. The map tiles, the sampling of normal
  mode, and the sampling of a replay have separate readers, so they do not delay each other.
- `flarmnet` downloads the [United FlarmNet database](product/traffic.md#database-refresh).
  `updraft_flarmnet` owns the parser and the lookup by address or registration. The core
  owns the parsed database and uses it for the [names of traffic](product/traffic.md#names).
- `ogn` requests [WeGlide Live traffic](product/traffic.md#requests-for-weglide-live-reports) for
  the visible map and the ownship position. Each response becomes one `OgnTraffic` input, and the
  core merges the reports with direct traffic. A status channel tells the Developer page whether the
  requests work. Three commands load the [flight, the pilot, the profile
  picture, and the flight track](product/traffic.md#weglide-requests) of a single glider from
  WeGlide for the frontend. The shell stores the flight tracks in `flight-tracks.sqlite` in the app data
  directory. Another command returns the stored track of a glider with its age, without a request.
- `weather` loads the [satellite images](product/weather.md#satellite-images) and the
  [rain](product/weather.md#rain). Each layer has its own loader, source, and tile grid, and stores
  its tiles in `satellite.sqlite` or `rain.sqlite` in the app data directory. A setting selects
  whether both also load images while the weather view is closed. The shell serves the loaded
  satellite tiles from memory under `updraft://localhost/satellite/`. Under
  `updraft://localhost/rain/`, it serves map tiles that it renders from the loaded blocks of the rain
  radar files. The synchronous `updraft_opera` crate reads the blocks and renders the map tiles on
  blocking workers. One status channel for each layer tells the frontend which images it can show, and
  which tiles or blocks they have. The frontend requests the map tiles of the rain again after each
  change of the blocks.

All HTTP requests to external servers use the client builder in `http`. It sends the same
`User-Agent` header with each request, for example
`Updraft/0.0.0-nightly.20261222+76b4eac (+https://github.com/Turbo87/updraft)`. The header gives
server operators the app version and a contact link. For privacy, it does not contain the platform
or the device.

These rules apply to the basemaps and the terrain:

- SQLite access and decompression run on blocking workers, outside the driver thread.
- Each change of the installed files starts a new generation. The resource URLs contain the
  generation, and the shell rejects requests for another one. The frontend then replaces
  the map source, which cancels pending requests and discards cached tiles.
- A status subscription first sends the current state. It identifies files by provider and
  catalog path, without absolute paths or raw errors. The root of the frontend owns the
  subscriptions, so navigation does not interrupt them.

A failed download, refresh, or installation keeps the previous file. The shell replaces each
file atomically.

The driver samples the terrain elevation at the position of each recorded sample. It also
samples it at the selected GPS position, the navigation target, the pinned targets, and
the task points, after each input or terrain change that affects them. It samples a free point
of the task only until this point has an elevation, and a waypoint only when its elevation
[can be unknown](product/waypoints.md#unknown-elevations). While the pilot flies or pins the task, it also samples the
place to which task navigation goes, because the [target](product/tasks.md#targets) of an area can move with each fix. It
applies the results to the core
before it takes the next input.

For the waypoint catalog, a background task of the shell samples the terrain, and not the driver.
It sends the same catalog to normal mode and to a replay, so that both have the same waypoint
generation. The task runs at startup and after each change of the terrain files, and sends a new
catalog only when a waypoint changes. The waypoint commands sample the terrain before they send a
catalog.

### Network state

The shell owns one network state for all online features. Each feature can read
the current state and wait for changes through a `watch` channel. The state is
unknown, unavailable, unvalidated, or validated. Android reports its default
network through the plugin. Desktop platforms keep the unknown state. The state
is a hint and does not prove that a server is reachable. Each feature owns its
request rate and retries, and handles failed requests in every state. Short
dropouts are not hidden. The core does not receive the state. The FlarmNet worker
pauses while the network is unavailable and retries early when it returns.

## State ownership

Shared domain state has one owner:

- The core owns flight instruments, selected source state, traffic, traffic
  records, airspace status, application settings, aircraft, the values of the day, and configured
  external devices.
- The shell owns platform handles, files, sockets, retries, and subscriber
  delivery.
- The frontend owns temporary presentation state, such as map position,
  mounted routes, open pages, and optimistic form values.

Frontend stores contain the current projection of core topics. They are not a
second authority. A fake client must follow the same command and topic contract
as the production client.

`AppState` owns the stores that all pages share. It applies the topics, the status
updates, and the changes of the mode. The root layout owns the routes and the
dialogs.

## Platform integration

The Tauri shell is the shipping application host. Desktop platforms use Rust
adapters where available. Android integration uses one Kotlin plugin for the
foreground service, permissions, internal GNSS, internal barometer, microphone, signing keys, and
Bluetooth SPP.

Platform code converts native events into typed shell inputs. It does not own
flight-domain policy. The core does not know whether bytes came from TCP,
Bluetooth, or a future transport.

## Testing

Tests run at the layer that owns the behavior:

- Rust unit and scenario tests cover parsers, domain state, source selection,
  effects, and deterministic time.
- Tauri tests cover the driver, command deserialization, storage, resources,
  and transport adapters.
- Frontend unit tests cover stores, formatting, components, and MapLibre data.
- Playwright tests cover complete frontend paths through the browser fake.
- Physical verification covers Android lifecycle and hardware behavior that
  automated tests cannot establish.

Storybook presents useful component states. It is not a second automated test
suite.

## Deferred architecture

The current architecture does not include these functions:

- an HTTP API
- remote or secondary clients
- multiple independent displays
- a general background-job framework
- a generic message bus
- a plugin system for domain features

A focused feature requirement can introduce one of these concepts later. That
change must define its ownership, security boundary, and test path before it
changes the current application path.
