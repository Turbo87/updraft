# Android Platform

Status: Current behavior

Android is the primary mobile target. The Tauri application uses one Kotlin
plugin for foreground execution, internal GNSS, the internal barometer,
Bluetooth SPP, microphone capture, network reports, signing keys, permissions, and
activity lifecycle events.

The app needs Android 8 (API level 26) or later. `cpal` plays the
[audio vario](../product/audio-vario.md) with AAudio, which older versions do not
have. The Gradle files of the app and of the plugin set this level.
`minSdkVersion` in `tauri/tauri.conf.json` must have the same value, because Tauri
uses it to select the linker of the NDK.

## CI build

CI builds one debug APK for the `aarch64` target and runs the plugin unit tests.

## Nightly release

The `nightly-android-apk.yml` workflow builds and signs the nightly APK once per
day. GitHub can start a scheduled run many hours late, or skip it. Each run
replaces the APK in the `nightly` prerelease and moves the `nightly` tag to the
commit of the build. The download URL of the APK does not change. The workflow
builds only `main`. A manual run on another branch skips all jobs.

GitHub updates the date of a release only when it publishes a draft. Each run
thus changes the prerelease to a draft after the upload and publishes it again.
The download URL does not work during this short time. If the second step fails,
the prerelease stays hidden until a later run or a rerun of the job publishes it.

The signing keystore and its password are secrets of the `nightly` GitHub
environment. Only workflow runs on `main` can use this environment. A changed
workflow on another branch can thus not sign an APK with the nightly
certificate. Do not add these secrets to the repository secrets, because all
branches can read those.

A separate job signs the APK. Only this job uses the `nightly` environment. It
runs no build scripts and no project dependencies, so these cannot steal the
key. They can still change the APK before the job signs it.

The version code of a nightly build is the UTC date of the build, for example
`20261222`. Builds of the same day have the same version code. The version name
also contains the commit, for example `0.0.0-nightly.20261222+76b4eac`. The app
recognizes a nightly build by `-nightly.` in this version name. In such a build,
[developer mode](../product/settings.md#developer-mode) is always on.

The same workflow builds `IGC-XUP.DLL` with this version name and keeps it with its
`README.txt` as the artifact `igc-xup-dll` for 14 days. It does not add the DLL to
the `nightly` prerelease. The APK does not depend on this job.

The Tauri and Android dependency versions are pinned. An upgrade must repeat
the lifecycle and generated-project checks that depend on those versions.

## Foreground session

Updraft starts `SessionService` while an activity is visible. The service
always uses the `connectedDevice` foreground-service type. It adds the `location`
type if the pilot allows location. It displays one ongoing low-priority
notification.

The service adds the `microphone` type when the [microphone](#microphone) starts
for the first time. Android 10 and earlier do not have this type. The service
keeps its types until it stops.

The session starts whatever the pilot answers to the permission prompts. Android
14 and later allow the `connectedDevice` type only with one of several
permissions. `CHANGE_NETWORK_STATE` is one of them, and it needs no prompt. The
app does not change the network state.

The session continues when the pilot removes the app from the recent apps. The
process ends instead if a permission prompt of the first session start is still
open. Android removes the prompt together with the app and reports no answer, so
the session cannot start in this process. The next app start shows the prompt
again. This process end also closes the Bluetooth connections and does not run
the Rust shutdown steps.

`SessionService` causes this process end if a Bluetooth device or the
microphone already uses it. An open audio file then keeps its `.part` suffix. If
the service does not run, Android ends the process.

The service holds one non-reference-counted partial wake lock for the active
session. The lock keeps the CPU scheduled while the screen is off. The service
releases it when the service stops.

A system restart with a null service intent does not contain the previous
session state. The service stops itself instead of keeping a notification and
wake lock for a session that it cannot resume.

Foreground-service startup reports success only after the service enters the
foreground. A security or lifecycle failure is returned to the Rust caller.

The session also runs without internal GNSS, because external devices do not
need it. The start returns the reason, and the Rust shell logs it.

Each return to the app repeats the start without permission prompts if internal
GNSS or the session does not run. It also starts the microphone if the pilot wants
the engine noise measurement and the microphone does not run. Internal GNSS and
the microphone therefore start after the pilot allows them in the Android
settings. A running receiver continues without an interruption. If Android refuses
the repeated start, the running session continues.

A session start succeeds while location is off for the whole device. Fixes
arrive when the pilot turns location on, without a repeated start. The status
query reports this state separately from the start.

## Quit

A quit stops `SessionService`, removes the application task from Recents, and
ends the process. Android owns the exit because Rust cannot wake its event loop
after Android removes the window.

The Rust `quit` command and the Quit action of the session notification run
the same Rust quit sequence. This sequence runs the shutdown steps, for
example the debug recording drain, before the platform exit. Only the first
quit request runs the sequence.

The notification action sends its quit request to `SessionService`. Android
can destroy the activity while the microphone still records. The service
therefore asks the microphone to stop directly. It waits up to 1.5 s for
the encoder to finish the FLAC file before it forwards the request to Rust.
Without a Rust channel, the service then quits on its own. If the process
still runs 8 s after the notification action, the service ends it.

## Permissions

Internal GNSS requires fine and coarse location permission. Android 12 and
later Bluetooth connections require Nearby Devices permission through
`BLUETOOTH_CONNECT`. The manifest also declares the foreground-service, wake
lock, and notification permissions needed by the session.

The microphone needs `RECORD_AUDIO`. The session start asks for it only while the
[engine noise measurement](../product/settings.md#flights-settings) is on, after
the prompts for location and Nearby Devices.

The permissions are independent. A denied Bluetooth permission does not disable
internal GNSS. A denied location permission does not invalidate a saved Bluetooth
configuration. Without the microphone, the IGC files have no engine noise level, and
Updraft detects engine runs only with the level of an external device.

The Settings interface reports whether bonded Bluetooth devices are
unsupported, unavailable because permission is denied, unavailable because
Bluetooth is disabled, or available. It also reports why internal GNSS does not
run.

## Microphone

`SessionService` runs one microphone for the engine noise level and for the debug
recordings. It records mono sound at 48 kHz with 16 bits. Updraft requests the
Android audio source `UNPROCESSED` when available. Otherwise it requests
`VOICE_RECOGNITION`. Android 12 and later show their microphone indicator all the
time while the measurement is on.

For the engine noise level, the plugin sends the sound in blocks of 0.25 s through
a Tauri channel. Rust calculates one level for each block. The core uses it for the
[IGC log](../product/igc-log.md#engine-noise-level) and as a fallback for the
[flight recording](../product/flight-data.md#engine-noise-level). A block has the
`elapsedRealtimeNanos` time of its end, as fixes and barometer samples do.

Android gives samples of 0 when it withholds the sound, for example during a call.
A block with only such samples gives no level. The microphone stays open, so the
sound returns without a new start. After an error of the microphone, or after 1 s
without samples, the plugin opens it again after 10 s.

## Microphone audio in debug recordings

**Microphone audio** has three choices. The app saves the choice across sessions.

- **Off** records no audio. This is the default.
- **Auto** records only around engine noise.
- **On** records during the complete debug recording.

Auto and On request `RECORD_AUDIO`. A debug recording
can start without microphone access. In this case the pilot can grant access
and retry from **Debug recordings** on the Developer page. Audio can include conversations.
Get permission from all occupants before recording.

**Close** and Android Back dismiss the map panel. **Stop audio** closes the
current segment and changes the saved choice to Off. Stopping debug recording closes
the segment and keeps the choice. A microphone error or storage limit stops only audio.
With On, the next segment requires a retry or a new debug recording.

Auto uses the sound and the levels of the [engine noise measurement](#microphone). While the
measurement is off, Auto starts no segment. During a debug recording, the plugin keeps the last minute of
sound in memory. A level of 300 or more starts a segment, which begins with this minute. The segment ends
after one minute without such a level. The map shows the microphone button only while a segment is open.

The encoder needs some seconds to write the first minute. When a segment stops in this time, the end of its
sound can be missing, because a stop must be fast.

The level of 300 is low on purpose. Short peaks without an engine also reach it, and Auto exists to
find their cause. If the measurement misses an engine, Auto records nothing. Use On to examine that.

After an interruption, for example a call, Auto continues with the next level. After an error of the
recorder, it waits 30 s. After a storage limit, it requires a retry or a new debug recording.

Rust starts and ends the segments with plugin commands, which fail while Android has destroyed the
activity. Auto then tries again every 30 s. An open segment continues until the activity exists again.

Two segments of Auto can contain the same sound when the second one starts less than one minute after
the first one ends. Each segment is a mono, 48 kHz, 16-bit FLAC file. Its name appends a sequence
number and `.flac` to the [debug file name](../adr/0010-debug-recordings-store-device-traffic-as-pcapng.md).
An unfinished file retains the `.part` suffix. The FLAC comments give the phone
manufacturer and model, Android and app versions, and the numeric Android
audio source.

The microphone interface in pcapng contains JSON timing reports. Each report
identifies the segment. When `captureFrame` has a value, `timeNanos` is the
`CLOCK_MONOTONIC` time of that frame. Otherwise it is the report time.
`frames` counts the samples sent to the encoder. It can differ from the
hardware frame position. Start a new timeline for each segment. A `gap`
report marks an interruption.

The 100 MB startup cleanup applies only to debug recordings without audio. This limit and the one for audio count
the files in the private folder and in the [public folder](#public-folder).
A group includes the debug file and all its segments, including partial files.
The app counts existing groups when a segment starts. During capture it checks
the growing group and free space before writes. It warns at 100 MB remaining
and reserves space for the last encoder blocks. Audio stops before the groups
exceed 1 GB or the device has less than 500 MB free. Debug data can continue
to grow. Deleting a closed group releases its budget at the next start.

A [replay](../product/replay.md#debug-recordings) ignores the audio segments and the timing
reports.

**Share debug data** sends only the pcapng file. **Share with audio** also
includes the segments. Deletion applies to the whole group. The app removes
the debug file last so a failed segment deletion can be retried.

## Public folder

The finished files are in `Android/media/<application ID>/` on the primary shared storage. Other apps, the user,
and a computer can reach this folder. The app needs no permission for it. Android deletes it when the pilot
uninstalls the app.

- `flights` has the [IGC files](../product/igc-log.md#public-folder).
- `debug` has the [debug recordings](../product/settings.md#debug-recordings) and their audio.
- `.nomedia` keeps the audio out of music players. The app creates this file before each move, and also moves files
  when this fails.

Apps with access to all files can read and change the folder directly. On older Android versions, this also applies
to apps with the storage permission. The app therefore does not trust the public files, and keeps its serial ID, its
key ID, and all other internal data private.

The private folders are on another file system. The app copies a file to a temporary name, syncs it, renames it, and
syncs the folder. Only then it deletes the private file. The next app start deletes the incomplete copies of a crash.

- **Locks:** the shared storage has no file locks. The app locks only the private files. It never writes to a finished
  public file, so public files need no lock.
- **Rename:** before Android 16, the shared storage has no rename that refuses to replace a file. The app checks
  the name directly before the rename. One lock covers both steps and the [file picker entry](#file-picker). It is a
  Kotlin object, because the entry also works when the Rust library is not loaded. Only an app with direct access can
  still create a file between the two steps.
- **Window:** a move also works while the app has no window. The app keeps the path of the folder after the plugin
  supplied it once, normally at the app start.
- **Free space:** a move needs the size of the files again. A debug recording moves only when 500 MB stay free after
  that, because a full storage would also stop the record of a flight. Otherwise it stays private.

## File picker

`PublicFilesProvider` shows the public folder in the system file picker. The title of the entry is the application
label, so each installed build has its own entry. The entry also works while the app does not run, and it never shows a
private file.

Other apps can read, create, change, rename, and delete files and folders after the user picks them. Access to a
folder includes the files that the app adds later. Android protects the provider with `MANAGE_DOCUMENTS`, which only the
system has.

- An app with read access cannot change a file. The provider rejects open modes such as `rt`, for which Android does not
  ask for the write access.
- A document ID is a path below the public folder. The provider rejects `.`, `..`, empty components, links, and names
  that are not exactly equal to a name in the folder. The shared storage ignores upper and lower case, but the access
  rights of Android do not.
- Create and rename never replace a file.
- Other apps cannot rename or delete the public folder, `flights`, and `debug`.
- The provider does not support the copy and move operations, because old Android versions do not check that their
  target is in the picked folder. File managers copy the content instead.
- A deleted or renamed document loses the access of all apps, because a later file can have its name.

## Internal GNSS

The plugin sends typed fixes through a Tauri channel. A fix contains latitude,
longitude, UTC time, the time on the `elapsedRealtimeNanos` clock, and a flag for
mock locations. Ellipsoid altitude, ground track, ground
speed, horizontal accuracy, and the used satellites are optional.

Only the [IGC log](../product/igc-log.md#fixes) uses the accuracy, the used
satellites, the mock flag, and the `elapsedRealtimeNanos` time. Navigation
therefore accepts mock locations. Debug recordings contain all values.

The accuracy is the radius that Android reports. It contains the true position
with a probability of 68 %.

Android marks the signals that a fix uses, and sends them separately from the
fix. The plugin lists each satellite once, also when the phone uses two of its
signals. It adds the satellites of the latest report to each fix. A fix has no
satellite list if the latest report is more than 3 s older than the fix. An empty
list means that the report contained no used satellites.

The Rust boundary rejects unknown fields. The core converts ellipsoid altitude
to mean-sea-level altitude. The plugin does not apply flight-domain source
selection or altitude policy.

## Internal barometer

The barometer runs from the app start to the end of the process. Android sends
samples in the background only while the foreground service of the session runs.
The plugin requests 50 Hz. The barometers of most phones deliver less often, for
example 25 Hz.

The plugin sends the samples in batches of 200 ms through a Tauri channel. Rust
passes each batch to the core, which uses it only for the
[IGC log](../product/igc-log.md#fixes). The `SensorEvent` timestamp of a sample
and the `elapsedRealtimeNanos` time of a fix are on the same clock, so the core
compares them directly. A sample can arrive late, for example 1 s when the screen
turns on. The hold time of the IGC log is longer than this delay and a batch
together.

Rust also writes each sample as one JSON packet on the `barometer` interface of a
debug recording. The packet time is the time of the sample, which Rust converts
from the `SensorEvent` timestamp. A barometer packet can therefore be older than
the packets of other interfaces before it. The first samples of a file can be
older than its start. Their packets have the time of the start.

## Bluetooth SPP

Each maintained SPP connection has an independent connection ID, request,
socket, reader thread, and event channel. Connections can run in parallel.

An attempt verifies that Bluetooth is available and enabled, permission is
granted, and the target is bonded. It then creates a secure RFCOMM socket for
the configured service UUID.

The plugin reports connected, byte, and terminal disconnected events. Byte
payloads use base64 across the Kotlin-to-Rust channel. Rust owns retry timing
and starts a new attempt after a terminal event when the device remains
enabled.

Cancellation targets one connection ID. It does not stop other attempts or the
shared foreground session. Service destruction drains pending and active
attempts and emits one terminal outcome for each attempt.

## Network reports

The plugin observes the default network of the app and sends the Android network
flags through a Tauri channel. The reports do not depend on the foreground
session or an activity. They continue for the life of the process. The manifest
declares `ACCESS_NETWORK_STATE`, which does not show a prompt.

Android 8 cannot report a suspended network. Android 8 and 9 cannot report a
blocked network. The plugin then reports these flags as false.

## Signing keys

The plugin creates, uses, lists, and deletes keys in the Android Keystore. Rust
decides when a key is necessary, and checks it. The keys are P-384 keys in the TEE
and not in the StrongBox, because the StrongBox supports only P-256.

Android normally creates a key in less than 1 s, but this can take about 20 s when
the phone must get new certificates from Google. The plugin therefore uses the
Keystore on a thread of its own, and not on the main thread.

A phone that cannot get these certificates uses its factory key without an error.
The Keystore also hides some errors. It then returns no certificates, or a list
without some keys. A key is missing only when the plugin returns no value for this
key.

A plugin command fails while no activity exists. The app can then neither create nor
use a key.

## Activity and screen lifecycle

`MainActivity` sets `FLAG_KEEP_SCREEN_ON`. This keeps the display awake while
the activity is visible. It does not replace the partial wake lock that keeps
the background session scheduled.

The Rust shell builds the first webview window at the end of Tauri's `setup`
closure. `setup` runs on the Rust event loop thread, and Android loads the page
on other threads. A window that exists earlier can send requests before the
shell manages the state that they need. Then commands fail and resource requests
panic. The frontend does not retry the topic subscription, so the page shows no
flight data until it reloads.

By default, Tauri builds each configured window before it calls `setup`.
`"create": false` in `tauri.conf.json` prevents this. A longer `setup` delays the
page. To show a page during startup, first make every early command and resource
request wait for its state.

The foreground service can survive activity destruction. Tauri then emits
`RunEvent::ActivityRequested` when a later launch creates an activity. The Rust
shell builds the configured webview window on that activity.

Each rebuilt window gets a new label. The new activity can exist before Android
destroys the previous one, so the two windows cannot share a label. The default
capability applies to all of these labels.

A new activity loads a new page. Tauri 2.13 does not tell the Rust shell that the
previous page is gone. A new topic subscription therefore ends the topic and
arrival streams of the previous page. The `page` module implements this
workaround and explains when it becomes unnecessary.

Back returns to the previous page. If there is no previous page, Android closes
the app. Tauri 2.13 handles Back only in the first activity of the process.
`MainActivity` therefore registers its own back callback in each activity. This
workaround is necessary until Tauri handles Back in every activity.

The app draws behind the system bars. `MainActivity` passes the safe areas to the
page, and ends the webview above the on-screen keyboard. Without this, the
keyboard covers the page, and the page does not know about it. In landscape, an
open keyboard leaves less than half of the height. The actions of a screen then
scroll with its content.

`MainActivity` destroys its webview when Android destroys the activity. wry 0.58
does not do this, so each destroyed activity would stay in memory with its page.
This workaround is necessary until wry destroys the webview.

## Validation limits

Automated tests cover typed plugin messages, registry behavior, service-state
transitions, the absence of a window before `setup`, the state that commands and
resource requests need, rebuilt window labels, the generated MainActivity flag,
the webview height above the keyboard, and Back and webview destruction after
activity recreation. The state test runs on desktop. It does not run Android
code or a cold start. Physical verification is still required for real
background limits, Bluetooth hardware, manufacturer behavior, and release
builds.

The records under [verification](../verification/) are historical
physical evidence. They do not extend this platform contract.
