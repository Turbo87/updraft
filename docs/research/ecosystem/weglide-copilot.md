# Ecosystem: WeGlide Copilot

## System overview

- **Version(s) examined:** 3.24.3
- **Date(s) examined:** 2026-12-29
- **Platform(s):** Android (`org.weglide.copilot`), iOS 17 or later (App Store id 6478563635), and a web app (`copilot.weglide.org`). WeGlide recommends the store apps. Only the store apps have the flight recorder and the logbook.
- **License:** Proprietary (WeGlide). Freemium with two paid tiers ("WeGlide Premium" and "SkySight") and a 14-day trial. The flight recorder, the live thermal and air mass maps, the glide range, and the final glide need a WeGlide plan. Live tracking and the FLARM connection are free since version 3.20.
- **Offline behavior:** Partial. The store listing promises worldwide terrain maps offline. The app keeps downloaded map tiles, and SkySight charts for the next five hours. IGC recording continues without a connection, but the app must reach the server before the recording to check the device clock. Live traffic, live thermals, and new weather images need a connection.
- **Configuration model:** Light. One WeGlide account supplies the aircraft, the units, the tasks, and the waypoint collections. The app settings cover the MacCready value, the glide range, landout fields, segments, map orientation, font size, and ENL. There are no pilot or aircraft profiles and no layout editor.

**Evidence.** This record uses the [web app](https://copilot.weglide.org), the [documentation](https://docs.weglide.org/copilot/), the [WeGlide magazine](https://magazine.weglide.org/weglide-live-update-en/), and the store pages with their release notes. "Absent" means that none of these sources show the feature. Statements that name the web app are not confirmed for the store apps.

**Architecture notes.** The web app uses Vue 3 and renders vector maps with **MapLibre GL JS**. WeGlide serves the base map, airport, airspace, landout field, and elevation tiles. Other services are the WeGlide account and live tracking servers, a WeGlide rain radar server with EUMETNET OPERA data, SkySight for satellite images and forecasts, Esri for aerial images, SoaringSpot for tasks, and streckenflug.at for landout fields.

## Feature inventory

**Status legend:**

- `●` **full** — present and works as a first-class capability
- `◐` **partial** — present but limited, awkward, or incomplete
- `○` **absent** — not present
- `?` **unknown** — could not be determined from available sources

### Map display & interaction

- `●` Vector / topographic map rendering: MapLibre GL + Protomaps vector base with airports, airspace, landout fields, peaks, water, places.
- `●` Terrain shading / elevation: hypsometric shaded relief + contour lines (major/minor) with labels + mountain peaks, from WeGlide terrain data.
- `◐` Map orientation (track / north / target up): only **north-up** and **heading-up**. No target-up.
- `○` Auto-zoom & circling zoom (mode-dependent): no auto-zoom or circling-zoom logic.
- `●` Manual pan & zoom.
- `●` Snail trail / flight trail: own track rendered.
- `●` Glide range ("reachability") line: the map shades the area that the glider cannot reach. The calculation uses the terrain, the MacCready value, the wind, and a clearance of 200 m or 1000 ft. Labels show the arrival height at reachable airports and landout fields. The web app does not show the range on the satellite, live air mass, and SkySight layers. See "Wind display" for the limit of the wind input.
- `●` Thermal markers on map: live thermals and historic thermal hotspots.
- `○` Markers / pilot events on map: the selected-map-object panel is generic, not user-placed markers or pilot events.
- `●` Waypoint & landable symbology / labels: waypoints (with hit-box), color-coded outlanding fields (green/yellow/red), airports, all labelled.
- `●` "What's here" query: tap opens panels for airspace ("Airspaces here"), airport, waypoint, thermal, and aircraft.

### Waypoints & navigation

- `●` Waypoint database: server-provided airports, landout fields, and the waypoint collections of the WeGlide account.
- `●` Landable vs non-landable distinction: dedicated outlanding-field layer (green/yellow/red quality) separate from airports and waypoints.
- `○` Nearest (waypoint / landable / airfield): no "nearest" list. The glide range shows the arrival heights on the map.
- `●` Go-to / direct navigation: "GoTo" draws a direct line to a target and shows the distance and the bearing correction. For a target with a known elevation, it also starts the final glide.
- `●` Waypoint details (info, image, runway, freq): the airport panel shows runway, frequency, and altitude. Airports and landout fields have an aerial view (WeGlide plan).
- `◐` Alternates / safety-landing selection: the glide range shows the arrival heights of the airports and landout fields on the map. There is no automatic selection.

### Cross-country tasks

- `◐` Racing tasks: racing-style task kinds are displayed, but there is no in-flight racing task computer.
- `◐` Assign Area Tasks (AAT): the AA/AAT kind is recognized and drawn, but no AAT area optimization/calculator.
- `●` Cross-country task types: task kinds cover DMSt, FAI, Triangle, Out & Return, Multi Triangle, Multi Rectangle, Rectangle, 3 TP, Goal, Grand Prix, Poland, US, UK, Free (display level).
- `◐` Observation zones & start/finish/turnpoint rules: task sectors are rendered, but zone rules/scoring are not evaluated on-device.
- `◐` Task manager (build / edit): tasks are **imported/selected** from WeGlide and SoaringSpot, not built or edited from scratch on the device.
- `○` Task calculator (in-flight required speeds etc.): none.
- `○` In-flight task edit: none.
- `○` FAI badge / record support: none. See "Approved / signed logger".
- `◐` Task import / export / declaration to logger: import from WeGlide and SoaringSpot, and **online declaration** with WeGlide. No export to an external logger.

### Glide computer

- `○` Flight modes + auto display switching (cruise/circling/final): no cruise, circling, or final glide display modes.
- `●` MacCready setting (manual): 0 to 5 m/s in steps of 0.1 m/s. Each launch starts with 1 m/s.
- `○` Auto MacCready (modes): none.
- `◐` Glide polar (library + custom): the polar comes from the WeGlide server for the connected aircraft. There is no polar editor.
- `○` Ballast / bugs / weight setup: none.
- `○` Speed to fly / speed command / risk factor: none.
- `◐` Safety heights / safety MacCready: fixed values without a setting. The required L/D of the final glide includes 200 m or 600 ft above the target. The shown arrival height does not subtract this reserve. The glide range uses a clearance of 200 m or 1000 ft. There is no safety MacCready.
- `◐` Final glide calculator (wind, altitude required): for one GoTo target, not along a task. It shows the arrival height, the required L/D, and the MacCready value. It uses the polar, the wind, and the elevation of the target. It needs a connected aircraft.
- `○` Task speed estimation: none. An average speed exists only for live gliders.
- `○` Optimal cruise track: none.

### Atmosphere & instruments

- `◐` Variometer display: "Vario (10s)", a climb value averaged over 10 seconds, for a selected live glider. No needle or gauge.
- `●` Average climb: averaged climb is a first-class value (thermal "average", Vario 10s).
- `○` Audio variometer: none.
- `○` Air-data inputs (external sensors): only the phone barometer. No airspeed or other external air data.
- `○` Wind estimation (circling / zigzag / compass / external): no automatic wind estimation in the web app. `?` for the store apps.
- `◐` Wind display & manual override: a wind display with manual speed and direction exists in the web app, but only the debug mode shows it. Without this input, the glide calculations assume no wind. `?` for the store apps. The thermal hotspots have a separate selection of the wind direction.
- `○` Thermal locator / assistant / centering aid: thermals/hotspots are shown on the map, but there is no live centering assistant.
- `◐` Thermal profile: the "Height of Thermals" map shows the live height of thermals by area, not a profile of one thermal.
- `◐` Convection forecast (cloud base etc.): SkySight `Convergence`, `Ridge Lift`, `XC Speed`, and `Wave`. No forecast of the cloud base. The height of thermals and the vertical airspeed are live maps of WeGlide, not forecasts.

### Weather

- `○` METAR / TAF: none.
- `●` Forecast overlays (SkySight / TopMeteo / RASP): **SkySight** `Convergence`, `Ridge Lift`, `XC Speed`, and `Wave`, with a separate SkySight subscription.
- `○` Wind aloft / weather-station data: none.
- `●` In-flight weather updates: weather satellite images from SkySight, rain radar from a WeGlide server, and live WeGlide maps of thermals, height of thermals, and vertical airspeed.

### Airspace

- `●` Airspace display (classes, filtering): classes A/B/C/D, control zone, danger, restricted, gliding, mandatory zone, FIS, special, with per-class styling. The web app has no filter.
- `◐` Proximity / incursion warnings + acknowledgement: the logbook can check a recorded flight for airspace violations before the upload. There is no real-time warning.
- `●` Airspace query / details: an airspace panel + "Airspaces here" + airspace information ("may contain errors" disclaimer).
- `◐` NOTAM handling: the web app can show NOTAMs on the map and in the airspace panel, but only for debug users. The release notes of version 2.3.0 describe the same limit.

### Traffic & collision awareness (FLARM)

- `●` FLARM Traffic on map: traffic from a FLARM or SoftRF device over Bluetooth. FLARM targets have their own symbol. The web app removes a target after 30 seconds without data.
- `●` OGN Traffic on map: live traffic of other gliders from WeGlide Live. Its sources are OGN, Copilot phones, ADS-B, and satellite or cellular trackers.
- `●` FLARM and OGN Traffic deduplication: the web app merges FLARM and internet traffic by the device ID and uses the newer position.
- `○` FLARM radar view: none in the web app. A list sorts the FLARM traffic by distance. It shows the direction, distance, relative altitude, climb, and track.
- `○` FLARM traffic dead reckoning: none in the web app. `?` for the store apps.
- `◐` Collision / proximity warnings: the traffic list shows the FLARM alarm level as "Caution", "Warning", or "ALARM". The web app has no alarm sound. `?` for a sound in the store apps.
- `●` Traffic details dialogue: the aircraft panel shows registration, aircraft type, pilot, takeoff, speed, altitude (MSL), Vario (10s), XC distance, and a barogram.
- `●` Traffic ID / registration lookup: search by registration in the aircraft database of WeGlide, which replaces the OGN Device Database.
- `◐` Team flying / buddy codes: aircraft can be **marked/unmarked** and live-tracking filtered by airport, but there are no FLARM buddy codes.

### Avionics & airframe

- `○` Battery / voltage monitoring: none.
- `◐` GPS status / connection / altitude source: warnings for a low GPS accuracy and a faulty barometer. No satellite-level GPS status.
- `●` Engine / powered flight (ENL, MoP, engine hours): **engine noise level (ENL) from the microphone**, once per second. The app writes it into the IGC file and sends it to WeGlide Live.
- `○` Radio frequency management / control: airport frequency is displayed read-only; no control.
- `○` Transponder (XPDR) control / squawk: none.
- `○` Switch inputs (gear / flap warnings etc.): none.
- `○` Multiple external devices / slave mode: one FLARM device at a time. No slave mode.

### Data fields (InfoBox system)

- `○` Configurable data-field grid: no InfoBox system; the UI is map-centric with fixed pills and slide-up cards.
- `○` Multiple data-field pages / layouts: none.
- `○` Per-flight-mode auto layout: none.
- `◐` Altitude / altimetry values (QNH, pressure alt, FL, AGL): GPS altitude (MSL), pressure altitude in the recording, and the arrival height at a GoTo target. No QNH, FL, or AGL selection.
- `◐` Speed values (GS / TAS / IAS / optimal): ground speed of live gliders. No TAS or IAS.
- `◐` Direction values (track / bearing / heading): the bearing correction to the GoTo target and the map heading. The web app has no compass heading.
- `◐` Time values (UTC / local / ETA / ETE / sunset / flight time): flight duration, takeoff/landing times, "active for", "last updated"; no ETA/ETE/sunset.
- `◐` Touch / gesture interaction with data fields: pills and slide-ups are tappable, but there is no data-field grid to interact with.

### Analysis & review

- `◐` Barograph / altitude trace: a barogram with the terrain for the selected live glider. `?` for own flights.
- `○` Climb history / thermal analysis: none in-app.
- `○` Wind analysis: none.
- `○` Glide polar analysis: none.
- `○` Task analysis: none in-app.
- `◐` OLC / contest analysis: the post-flight analysis view shows takeoff/landing/duration/date + airspace crossings; full scoring/optimization happens after upload to WeGlide, not on-device.
- `○` Airspace cross-section: a crossings _list_ exists, but no vertical cross-section view.

### Contest / WeGlide optimization (live)

- `◐` Live WeGlide optimization in-flight: the server calculates the XC distance of the live gliders.
- `●` Flight trace maintenance: continuous track recording and live-track maintenance.
- `◐` Live scoring / achieved distance: the aircraft panel shows the achieved XC distance. The web app shows no ranking.

### Live tracking

- `●` Live tracking upload (OGN / SkyLines / cloud): a connected aircraft sends one position per second with the ENL value to WeGlide Live. The app sends missed positions after a loss of the connection. It also relays the received FLARM traffic, except targets with the no-track flag. A connection to an aircraft lasts 18 hours and shows the name of the pilot.
- `◐` Retrieve / crew comms / position sharing: live view of others and "mark aircraft". No retrieve or crew-chat feature.

### Instrument & device connectivity (I/O)

- `◐` Bluetooth: FLARM and SoftRF devices only. Bluetooth Classic works only on Android, after pairing in the system settings.
- `◐` BLE: FLARM and SoftRF devices only, on Android and iOS.
- `○` Serial: none. A FLARM without Bluetooth needs a serial-to-Bluetooth adapter.
- `○` USB: not present.
- `●` TCP/IP / network: internet services only. The app does not connect to avionics over Wi-Fi.
- `◐` NMEA input parsing: the web app reads `PFLAA`, `PFLAU`, `PGRMZ`, `GPGGA`, and `GPRMC` from the FLARM connection.
- `○` NMEA / data output (drive other devices): none.
- `○` Positioning source selection (internal / external): no selection. The navigation uses the GPS of the phone. The web app uses the FLARM position only to place the FLARM traffic.
- `◐` Vendor protocols (LXNav / FLARM / …): the FLARM traffic sentences. No LXNAV or other vendor protocols.

### Data & file management

- `○` Waypoint files (CUP / …): waypoints come from the WeGlide server; no CUP import.
- `○` Airspace files (OpenAir / CUB / …): airspace comes from the server (openAIP-sourced); no OpenAir import.
- `●` Terrain / topology / map data: vector tiles and elevation tiles from WeGlide servers, stored on the device.
- `◐` In-app data download & updates: the app stores the tiles that it downloads. The web app has no manager for region downloads. `?` for the store apps.
- `◐` Aircraft / plane profiles (polar, ballast, reg, comp ID): the aircraft comes from the WeGlide database with registration, competition ID, and polar. No ballast or bugs setting.
- `○` Handicap / polar lists: none.

### Logging & recording

- `●` IGC flight log recording: the store apps record GPS, pressure altitude, and ENL in the background, detect takeoff and landing, and keep a local logbook. The recording needs a WeGlide plan.
- `◐` Approved / signed logger (badge / record): the store apps sign the IGC file after a validation of the device. WeGlide accepts it for all its competitions, including national ones. The sources do not show an FAI approval for badges or records.
- `◐` Flight replay: a demo mode replays a public WeGlide flight. `?` for a replay of own recorded flights.
- `○` Pilot events / markers logging: no PEV/marker logging into the IGC.

### Configuration & UI

- `○` Configuration profiles (per user / per aircraft / global): single account, no profiles.
- `○` Screen layout / data-field geometry: fixed map-centric layout (pills + slide-ups); only layer visibility and font size are adjustable.
- `◐` Day / night / high-contrast modes: the app ships a dark UI theme; no explicit user day/night map toggle observed.
- `●` Units: metric and imperial (m/ft; km/h, kn, mph; m/s).
- `◐` Input / gestures / hardware buttons: touch/gestures on map and controls; no hardware-button mapping.
- `●` Language / localization: English, German, and French, selected by the device language.

### Additional features (outside the shared taxonomy)

- `●` SkySight forecast suite as premium layers: `Convergence`, `Ridge Lift`, `XC Speed`, and `Wave`.
- `●` Live weather-satellite imagery with a time slider.
- `●` Rain radar overlay: from a WeGlide server with EUMETNET OPERA data.
- `●` Thermal hotspots: a database of historic thermals, in addition to the live thermals from glider positions.
- `●` Live glider network: names, XC distance, and speed from WeGlide Live.
- `●` Freemium monetization: native in-app purchases + Paddle web checkout, "WeGlide Premium" and "SkySight" tiers, 14-day trial, restore purchases.
- `◐` Security/identity: device validation for the flight recorder. `?` for a biometric login.
- `●` One-tap upload of the recorded flight to WeGlide (Export IGC / Export JSON / Upload / View on WeGlide).
- `●` Live air mass maps from the positions of all gliders: height of thermals and vertical airspeed.
