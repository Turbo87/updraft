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

Updraft does not use an HTTP server in its current application path. Remote
clients and multiple displays are deferred. They must not shape the current
architecture without a concrete requirement.

## Core

`updraft_core::Core` is a deterministic state machine. It does not perform I/O,
read a system clock, create threads, or depend on Tauri or Tokio.

The shell applies one typed `Input` at a shell-supplied monotonic `Timestamp`.
Each input declares its response type. `Core::apply()` returns that response and
a list of `Effect` values.

Effects request external work. The current effects publish a topic, open or
close a transport, persist settings, aircraft, or the values of the day, or
start, append to, or discard the flight recording. The shell matches effects exhaustively. Pure calculations stay in
the core.

The core owns the flight recording rules. It keeps the UTC of the first and the
last sample and emits one record effect for each new fix of the selected source.
It also keeps the shell UTC of the last sample, which it derives from the
`UtcTick` input. The core owns the open flight boundary question. The
`flightBoundaryQuestion` topic publishes it, and the `start_new_flight` and
`continue_flight` commands answer it. The Main Menu New flight action also
uses `start_new_flight`. The core does not persist the question.
After each record effect, the `trail` topic publishes the new sample, the UTC
of the first sample, and the maximum MSL and AGL altitudes of the recording. The shell
stores the samples in `state.sqlite` in the app data directory and adds the
terrain elevation and the shell UTC of the record effect. At startup, the shell reads all samples and their terrain elevations before any transport
starts. The driver applies them, the stored shell UTC of the last sample, and
the current shell UTC as one `RestoreRecording` input before `Start`. The core
discards a recording when the shell stored its last sample more than 3 hours
before the current shell UTC. The fix UTC does not affect this rule. Otherwise it continues the recording rules from the last
sample, calculates the maximum altitudes again from all samples, and seeds the
wind estimate from its wind. It keeps the UTC and the
position of each sample and derives task progress from them. Restore emits no
per-sample effects. See [Flight recording](product/flight-recording.md).

The shell calculates the contest routes and scores on its own thread, because a
calculation can take seconds. `ContestScorer` in `updraft_core` owns the
calculation and uses the `aeroscore` crate. The thread gets the restored samples
at startup and then each recording effect. It returns each result as a
`ContestCalculated` input with the UTC of the first sample. The core ignores the
result of another recording. It publishes the `contest` topic, which has no
result until the first calculation for a recording is complete. Before each
calculation, the thread gets the glide values for the way home with a
`GetGlideSnapshot` query. See [Contest scores](product/contest-scores.md).

The core owns the selected goto target and ordered pinned targets. It emits
guidance for both. The shell saves target choices and restores them at startup.
It supplies offline
terrain samples for map targets. Traffic targets retain their latest reports
in memory after traffic-list expiry. Only traffic IDs are saved. Pins and the
primary target use separate storage files.
The core also owns the saved ordered task and its progression. Primary navigation
can refer to the task without copying its current waypoint. A shell worker saves
automatic progress changes. Task restoration does not resume a stopped task or
infer crossings across an interruption.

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
has the current value of every topic, and the frontend applies them in one update. The
driver adds the topics to its queue and never waits for the webview. The router thread
sends them in order and discards the waiting topics of a page or a mode that another one
has replaced.
See [ADR 0008](adr/0008-drivers-publish-to-the-webview-through-one-router.md).

A [replay](product/replay.md) has a second driver with its own core, as
[ADR 0011](adr/0011-replay-and-demo-mode-run-in-a-second-core.md) describes. `CopySetup`
returns this core with the setup of normal mode and without flight data. `Player` replaces
the device clock and supplies the recorded data as one device. It moves the
[mode clock](adr/0009-each-mode-has-its-own-clock.md) in steps that depend only on the
file. The webview confirms each clock of the `replay` topic, and the mode clock waits when it
is too far ahead. The callbacks of this driver save nothing. It has its own terrain reader and its own
contest thread, and its trail exists only in memory.

`Modes` owns both drivers. A switch starts a new topic stream, whose first message has the
full state and the ID of the mode. Each command declares the modes that it reaches:

- `CommandMode` is the mode that the pilot saw. The app saves changes of the task and the
  targets only for normal mode.
- `SharedSetup` applies a change to all modes. No replay can start during such a change.
- `NormalMode` rejects the command during a replay.

The shell owns work that crosses a process or platform boundary. This includes:

- TCP and Android Bluetooth SPP connections
- Android foreground execution and internal GNSS
- application settings, aircraft, and airspace-source storage
- native file selection
- Tauri commands and channels
- custom resource responses

Airspace and waypoint storage share encoded source-file paths, atomic file
replacement, removal, and directory traversal. Their loaders own format parsing,
catalog errors, and the policy for unreadable source directories.
Storage changes precede catalog publication. A publication failure reports an
error and retains the disk change. Restart reloads the stored files.

Transport workers send bytes and connection state back through the driver.
The core decides which configured transports should be active. The shell owns
connection attempts, cancellation, retries, and platform APIs.

## Frontend protocol

The frontend uses one `UpdraftClient` interface. The production implementation
uses concrete Tauri commands. Browser tests and Storybook use a fake client.
The fake client does not copy core rules for navigation, pinned targets,
recent targets, tasks, settings, aircraft, glide performance, QNH, and external
devices. It also does not copy the shell rules for airspace and waypoint files.
It records these commands, and tests emit the resulting topics.
Components do not import a client implementation directly.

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

Resource projection and serialization run outside the driver thread. The
core can own an immutable canonical dataset when domain queries need it. The
shell owns platform storage and the frontend-specific resource representation.

The shell loads a saved Enroute basemap and terrain catalog before starting one asynchronous
refresh at startup. The retry command shares its refresh lock. HTTP, parsing,
and cache-write failures retain the previous catalog and last-success time.
The cache file is replaced atomically. Its modification time records the last
successful refresh. Native status distinguishes missing data, refresh progress,
and failure. The frontend shares catalog and download subscriptions across
navigation. Country selection and the library submit paths to the native queue.
Catalog HTTP requests have a 30-second timeout and a 4 MiB response limit.
Rustls uses bundled Mozilla trust roots, with certificate and hostname
verification enabled. The client does not require Android JVM verifier setup.

`updraft_flarmnet` owns United FlarmNet parsing, normalization, and the lookup
by address or registration.
The core selects eligible traffic address types and attaches matching records.
The shell loads a saved United FlarmNet database before its startup download.
One worker owns refresh and retry timing. It validates and atomically saves each
replacement before sending it to the core. The core owns the parsed database and
enriches published traffic. Database changes do not refresh traffic report age.
Android resume events wake the worker to check its deadline. The
[traffic contract](product/traffic.md) defines the schedule and failure behavior.

The shell also requests OGN traffic. `OgnService` selects the areas from the visible map and
the ownship position, owns the request rate, and parses the responses. Each response becomes
one `OgnTraffic` input with the server time. The core merges the reports with direct traffic.
The frontend reports the visible map with the `set_traffic_viewport` command. See
[OGN requests](product/traffic.md#ogn-requests).

The shell owns one network state for all online features. Each feature can read
the current state and wait for changes through a `watch` channel. The state is
unknown, unavailable, unvalidated, or validated. Android reports its default
network through the plugin. Desktop platforms keep the unknown state. The state
is a hint and does not prove that a server is reachable. Each feature owns its
request rate and retries, and handles failed requests in every state. Short
dropouts are not hidden. The core does not receive the state. The FlarmNet worker
pauses while the network is unavailable and retries early when it returns.

The shell also reads offline Enroute MBTiles files and serves vector tiles
under `updraft://localhost/basemap/`. SQLite access and gzip decompression run
on blocking workers. The frontend uses Tauri's platform-specific resource URLs.
A native basemap status subscription sends the initial generation and file
states through a Tauri channel. Basemap identities contain the provider and
catalog-relative path, without absolute filesystem paths or raw load errors.
Startup discovers nested managed basemaps and ignores flat development files.
Before loading managed inventories, startup removes abandoned partial downloads.
Cleanup matches only the downloader's filename prefix and suffix and skips
symlinks. Cleanup failures are logged without preventing startup.
The subscriber can explicitly close its channel registration.
The frontend app root owns this subscription and shares its latest status with
the Data library and map. Navigation does not interrupt status updates.
Basemap activation writes its marker on a blocking worker and publishes a new
generation under the inventory lock. Tile URLs include this generation. The
shell rejects stale generations, and the frontend replaces the basemap source
to cancel pending requests and discard cached tiles.
Removal closes the SQLite connection before deleting the file and marker.
Failures retain the inventory entry for retry and publish the remaining tile state.

Rust owns one FIFO download queue for basemaps and terrain. Transfers write temporary files and install
completed files atomically. Installation and removal coordinate under the queue
lock so a cancelled replacement cannot reinstall a removed dataset. Transfer
failure preserves installed bytes. Progress notifications have a 100 ms minimum
interval. Queue transitions publish immediately. The frontend queries installed
timestamps for update availability and filesystem metadata for file details.

Offline Enroute terrain follows the same shell boundary. The shell serves
encoded elevation tiles and installed attribution under
`updraft://localhost/terrain/`. MapLibre decodes the tiles for hillshade and
elevation colours. The synchronous `updraft_terrain` crate owns read-only SQLite
access, file validation, combined metadata, Terrarium decoding, interpolation,
and the decoded tile cache. The shell selects files and runs blocking reads.
Map tiles, the numeric sampling of normal mode, and that of a replay have separate
readers with the same files in the same order. Each reader has its own lock. A tile request holds the inventory lock
only while it checks the generation and selects the map reader. Tile reads and
inventory changes therefore do not delay sampling.
Source changes invalidate the cached tiles and missing-tile results.
The shell closes a file in all readers before it replaces or deletes the file.
Each inventory change opens the enabled files again, replaces the files of all
readers, and waits for running tile reads before it publishes the new generation.
Sampling uses the previous files until the new files are open. While a file is
replaced, it gives no elevation. Each generation has a new map reader. A tile
request that still waits after the change finds its old reader empty and gets HTTP
404.
The driver samples numeric terrain elevation at the selected GPS position, the
navigation target, and the pinned targets after each input that changes them. It
applies the position-associated results to the core before it takes the next input.
A terrain change also starts the lookups, so a driver without inputs gets them too.
The core publishes terrain elevation and AGL through the instruments topic. The
core creates the trail sample of a fix before this lookup, so the AGL in the
`trail` topic uses the terrain elevation of an earlier fix.
The terrain inventory retains disabled and unavailable files. Only active files
contribute tiles and metadata. Startup validation establishes one tile size from
the first valid enabled file with tiles and excludes incompatible files.
Validated metadata remains in memory until activation, installation, removal,
or restart.
Disabled markers prevent files from being opened or validated.
Terrain status subscriptions send the initial inventory under the same lock
that registers the channel. The payload contains a generation number, managed
identities, and active, disabled, or unavailable states. Absolute paths and
diagnostic errors stay in the shell. Like basemaps, terrain startup discovers
nested managed files and ignores flat development files. Unsubscribe removes
only the requested channel and is idempotent.
The frontend client exposes terrain status through this channel. Closing stops
local delivery immediately and waits for registration before native unsubscribe.
The fake client retains the latest terrain status for new subscribers.
The app root owns the terrain subscription and shares its status with the Data
library across navigation.
Terrain metadata and tile URLs include the inventory generation. The shell
rejects other generations with HTTP 404 and disables response caching.
Activation persists the selected marker before rechecking enabled files and
publishing a new generation. Disabled files stay unopened. The frontend replaces
the terrain source and restores its layers to refresh metadata, tiles, and
credits together. The shared activation queue also owns terrain changes.
Removal closes the selected file in all readers before deleting the file and its
disabled marker. It rechecks remaining enabled files and publishes the resulting
inventory, including after a deletion failure. Failed removals remain retryable.

## State ownership

Shared domain state has one owner:

- The core owns flight instruments, selected source state, traffic, airspace
  status, application settings, aircraft, the values of the day, and configured
  external devices.
- The shell owns platform handles, files, sockets, retries, and subscriber
  delivery.
- The frontend owns temporary presentation state, such as map position,
  mounted routes, open pages, and optimistic form values.

Frontend stores contain the current projection of core topics. They are not a
second authority. A fake client must follow the same command and topic contract
as the production client.

## Platform integration

The Tauri shell is the shipping application host. Desktop platforms use Rust
adapters where available. Android integration uses one Kotlin plugin for the
foreground service, permissions, internal GNSS, and Bluetooth SPP.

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
