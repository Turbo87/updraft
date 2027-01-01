# Documentation

This index is the entry point for Updraft documentation. Documents have one of
four roles. Do not combine the roles when you interpret a requirement.

## Current system

- [Application architecture](architecture.md) defines the current ownership and
  integration boundaries.
- [Product scope](product-scope.md) classifies target, partial, excluded, and
  undecided capabilities without implying delivery status.
- [Users](users.md) describes the setups and activities that features must serve.
- [CSS](css.md) defines current frontend styling rules.
- [Brand assets](brand/README.md) define the logo, icon, and brand colours.
- [Glossary](../CONTEXT.md) defines project terms.

Code and tests define implemented behavior. Open issues with the label
[`ready-for-agent`](https://github.com/Turbo87/updraft/issues?q=is%3Aissue%20is%3Aopen%20label%3Aready-for-agent)
define accepted behavior that is not implemented yet. Other open issues are
backlog. They are not accepted designs or delivery commitments.

## Product design

Product documents define current user-visible behavior. The pull request that
delivers a slice of a spec updates them. A spec issue closes when its last slice
is delivered.

- [Settings](product/settings.md) defines current navigation, ownership,
  persistence, and presentation behavior.
- [Aircraft](product/aircraft.md) defines the stored aircraft, the active
  configuration, and persistence.
- [Pilot](product/pilot.md) defines the name and the masses of the pilot, and their
  persistence.
- [Flight setup](product/flight-setup.md) defines the crew, the baggage, and the
  takeoff mass.
- [External devices](product/devices.md) defines supported connections,
  lifecycle, ordering, and Settings behavior.
- [Flight data](product/flight-data.md) defines source priority, freshness,
  selection, and frontend projection.
- [Audio vario](product/audio-vario.md) defines the tone, its climb value, and its output.
- [Flight recording](product/flight-recording.md) defines the recording rules
  and recovery after a restart.
- [IGC log](product/igc-log.md) defines the IGC file that Updraft writes for each flight.
- [Flight state](product/flight-state.md) defines the detection of takeoff, launch
  method, release, landing, and circling, and the published values.
- [Replay](product/replay.md) defines the replay of IGC files, NMEA files, and debug
  recordings, its controls, and the values that it shares with normal mode.
- [Contest scores](product/contest-scores.md) defines the contests, the use of the
  flight recording, the projections, and the published result.
- [Airspace](product/airspace.md) defines import, canonical data, storage,
  resources, and current map presentation.
- [Weather](product/weather.md) defines the weather view, the satellite images, the rain, and their
  requests.
- [Waypoints](product/waypoints.md) defines CUP and CUPX import, independent sources,
  map symbols, arrival margins, and waypoint details.
- [Basemap](product/basemap.md) defines offline Enroute files, the bundled world
  map, tile lookup, zoom limits, and attribution.
- [Terrain](product/terrain.md) defines offline elevation tiles, hillshade,
  elevation colours, and source attribution.
- [Traffic](product/traffic.md) defines FLARM observation, identity, freshness,
  topic updates, map presentation, and details.
- [Automatic MacCready](product/automatic-maccready.md) defines how Updraft sets MC from the
  climbs of the flight and from the height above the glide path to the finish.
- [Ordered tasks](product/tasks.md) defines route editing, the task panel, progression,
  restarts, and independent task guidance.
- [Pinned targets](product/pinned-targets.md) defines independent pins, matching,
  guidance, and persistence.
- [Goto navigation](product/navigation.md) defines primary targets, guidance,
  traffic loss, and saved-target recovery.
- [Flight View](product/flight-view.md) defines the map session, position follow
  mode, the distance circles, the infoboxes, and the control sheets.
- [Map inspector](product/map-inspector.md) defines the sheet for a selected map position,
  its results, and its effect on the camera.

## Decisions

[Architecture decision records](adr/) state a decision that is hard to
reverse, and the reason for it.

## Research

Research documents record dated observations and analysis. They inform product
decisions but do not define Updraft behavior.

- [Research index](research/README.md) defines the evidence and freshness rules.
- [Ecosystem research](research/ecosystem/README.md) contains dated capability
  inventories for related navigation systems and avionics.

- [Technical investigations](research/investigations/README.md) contain dated
  root-cause evidence for resolved or constrained problems.

## Verification evidence

Verification documents record manual or physical checks that automated tests
cannot prove. They describe the tested environment, result, and limitations.

- [Verification records](verification/README.md) contain dated manual and
  physical test results.

## Development guides

- [Android platform](development/android.md) defines the current build,
  foreground-session, permission, public-folder, file-picker, GNSS, SPP, and activity boundaries.
- [Replay server](development/replay.md) defines the current NMEA and IGC TCP
  replay tool for development and manual testing.
- [Testing](development/testing.md) defines test ownership, local checks, and
  the limits of each test layer.
- [Website](development/website.md) defines the download page and its deployment.
