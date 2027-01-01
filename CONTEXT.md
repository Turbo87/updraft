# Updraft

Updraft is a cross-platform soaring flight computer. This glossary defines the project terms.

## Language

**AAT**:
Assigned Area Task (competition task type with area turnpoints).

**Active task**:
the task that the pilot opened. Updraft guides along it, and the IGC file declares it. Also called the open task. A closed task can be open in this sense too.

**Add mode**:
the mode of the task editor in which each tap on a waypoint on the map adds a point to the task.

**AGL**:
height Above Ground Level.

**Airborne**:
in the air between the takeoff and the landing. A glider that hovers without ground speed is airborne.
_Avoid_: flying, in flight, as the name of the state

**Aircraft database**:
the United FlarmNet file on the device. It combines the records of FlarmNet, the OGN device database, and the WeGlide device database, and gives the registration, the type, and the competition ID for a radio ID.

**Aircraft family**:
a group of aircraft presets that pilots know under one name, such as Discus 2. It does not follow the type certificate.

**Aircraft preset**:
a read-only, built-in catalogue entry for one airframe variant (fuselage and engine), with one or more preset configurations. Not a device config.

**Aircraft profile**:
a specific user aircraft (registration, competition ID) created from a preset or from scratch, with per-field overrides. Only one active at a time.

**Airspeed source**:
a device that supplies measured true or indicated airspeed.
_Avoid_: TAS input, TAS source

**Area**:
an intermediate point of an AAT. The pilot decides how far to fly into its observation zone. A reached area thus stays the next point until the pilot selects another point, or until the glider reaches the following one from outside of its zone.

**Arm**:
the distance of a part of the aircraft behind the reference datum of the flight manual. It is negative in front of the datum.
_Avoid_: lever arm, moment arm

**BLE**:
Bluetooth Low Energy.

**Buddy**:
an aircraft that the pilot marked with a color, to find it again on the map and in lists.
_Avoid_: friend, team member

**Caution zone**:
the rear part of the permitted range of the center of gravity that the flight manual permits but advises against. It ends at the aft limit.

**Center of gravity**:
the mean arm of everything on board, weighted by the masses. The flight manual gives its forward and aft limits.
_Avoid_: CG, balance

**Circling**:
flight in circles to one side, usually to climb in a thermal. Updraft confirms it after a turn of 180 degrees.
_Avoid_: thermalling, as the name of the turn value

**Client**:
a frontend connected to the core (local Tauri webview, browser, or secondary client on another phone/tablet). Never a connected instrument.

**Climb average**:
the average rate of the climbs in a flight, in which a later climb has more weight. In the automatic mode, it is the lowest MC.
_Avoid_: average climb, which is the climb of a target over some seconds

**Closed task**:
a task with at least three points whose start and finish are at the same place. All other tasks are open.

**Competition ID**:
the letters and digits on the tail fin of a glider, such as AB. FlarmNet calls it the call sign.

**Contest route**:
a route through recorded fixes that obeys the rules of an online contest, such as an FAI triangle. Not a task.

**Control sheet**:
a sheet over the Flight View with a few controls for the flight, such as MC or the QNH, opened by the Main Menu.

**Covered distance**:
the part of a task that the glider has behind it. In a racing task, this is the way from the start over all points to the finish minus the remaining distance, but not below 0. In an AAT, it is the way to a place in a reached area, plus the part of the way to the next area that the glider covered. The places that give the longest distance count. The way begins at the center of a start line and of the start of a DMSt task, and at the place of the start for another start zone. The task panel does not show it.

**CUP**:
SeeYou waypoint/task file format.

**CUPX**:
SeeYou file format with the data of a CUP file and the images of its waypoints.

**Dead reckoning**:
the short, display-only advance of an aircraft symbol from its latest received position along its ground speed, track, and turn rate.
_Avoid_: projection, interpolation, animation

**Debug panel**:
the panel on the Flight View with the values that no infobox shows directly, such as the raw vertical speed. It is a tool for developers.
_Avoid_: debug overlay

**Debug recording**:
a developer file with the data that devices and sensors exchanged with normal mode, and the time of each exchange. Not a flight recording.

**Demo mode**:
the overlay that simulates a flight under the control of the user.
_Avoid_: simulator mode

**Derived airspeed**:
true airspeed that Updraft calculates from ground velocity and wind when no airspeed source supplies it.
_Avoid_: inferred airspeed, estimated airspeed

**Detour**:
the distance by which a new point makes a task longer.

**Developer mode**:
the setting that shows the Developer page in the Main Menu. It is always on in debug and nightly builds, and saved in release builds. Unlike normal mode, a replay, or demo mode, it has no flight data of its own.

**Device**:
a connected instrument (GPS, vario, FLARM). Never a phone/tablet running the app, which is a client.

**Distance circles**:
the circles at fixed distances around the ownship on the map.
_Avoid_: range circles, range rings, because the range is how far the glider can glide

**Distance range**:
the lengths of the shortest and of the longest route through the areas of an AAT, from the center of the start to the finish. They end at the same place as the last leg.
_Avoid_: range without another word, because the range is how far the glider can glide

**Empty mass**:
the mass from the weighing report of an aircraft, without removable equipment and trim ballast. A preset has only a typical empty mass.

**Emergency mode**:
the navigation-target mode that shows up to three suitable landables and highlights the one currently selected.

**Engine noise level (ENL)**:
a 0 to 999 measure of engine noise, as defined by the IGC specification, from a device or the microphone of the phone or tablet.

**Engine running**:
the state that Updraft derives from the engine noise level.

**Entered value**:
a name, a frequency, or a note that the pilot typed for the aircraft of a traffic target. It replaces the received value.
_Avoid_: own value, custom name

**Estimated netto**:
netto from vertical speed and the polar sink at ground speed, used when no measured or derived airspeed exists.
_Avoid_: netto fallback, uncompensated netto

**Estimated relative vario**:
estimated netto minus the minimum sink of the polar.

**Figure-eight pattern**:
at least three turns to alternating sides that stay in one place, usually in the lift of a ridge or a wave. Long beats are the same pattern. The search for a thermal is not, because the glider moves on.
_Avoid_: reversing, S-turns

**Final glide MC**:
the MC at which the arrival height at the finish of the task is 0. It shows the spare height as a speed reserve.

**FLARM**:
collision-warning system ubiquitous in European gliding.

**FL (Flight Level)**:
pressure altitude in hundreds of feet referenced to 1013.25 hPa.

**Flight recorder**:
the component that records the current flight into a flight recording.

**Flight recording**:
the stored, time-ordered fixes of one flight, with the values derived for each fix, produced by the flight recorder. Not a debug recording.

**Flight state**:
what Updraft detects about the flight from the samples of the flight recording, such as airborne. A provisional value can still move or disappear. A confirmed value is final.

**Flight View**:
the primary in-flight UI containing the map, Situation Bar, infoboxes, and flight controls.

**Focused target**:
the one active navigation target that currently drives guidance, calculations, and target-dependent infoboxes.

**Free point**:
a task point that is not a waypoint. It has coordinates and no name.
_Avoid_: map position, which is a goto target

**GPS-only**:
a setup whose only flight-data input is GPS. It has no pressure altitude, no airspeed source, and no other sensor input.

**IGC file**:
FAI-standardized flight log format.

**IGC log**:
the IGC file that Updraft writes for one flight, and that stays after the next flight. Not the flight recording.

**Infobox**:
a configurable cell that shows flight information or provides a small, focused control. Its content is not limited to navigation.

**Keyhole**:
an observation zone that is a sector together with a small cylinder around the task point. It has one outline. The 10 km keyhole is the one of the German contest rules. The open keyhole of the DMSt and FAI rules has no outer limit.

**Launch**:
the way into the air from the takeoff to the release.
_Avoid_: tow, unless it is an aerotow

**Landing**:
the end of a flight, at the end of flying speed and not at the standstill.
_Avoid_: touchdown, as the name of the published time

**Leg**:
the line between two task points that follow each other. Its length and its direction apply to the centers of the points. The length of the last leg can end at the edge of the finish cylinder.

**Line of equal distance**:
the places in an area of an AAT that give the same task distance as the place of the route in flight in this area. The map shows them as a dashed line up to the edge of the area.

**Log file**:
the text file with the technical messages of the app for one UTC day. Not an IGC log.

**MacCready**:
speed-to-fly theory parameter (expected climb rate).

**Map inspector**:
the UI opened by tapping the map to inspect a selected position and any nearby objects.

**Main Menu**:
the full-screen root for screens outside the Flight View, opened by the Flight View's Menu control.

**Manual target**:
the target of an area that the pilot moved with a drag or a tap, or fixed. It stays at its place until the pilot moves it again or makes it automatic. It is stored with the task.

**Maximum start height**:
the highest altitude above MSL that a contest permits at the start. A higher start still counts, but Updraft shows a warning.

**Maximum start speed**:
the highest ground speed that a contest permits at the start, as the average along the track from 8 seconds before to 8 seconds after it. A faster start still counts, but Updraft shows a warning.

**Minimum finish height**:
the altitude above MSL that a contest wants at the finish. A lower glider still reaches the finish, but Updraft shows a warning.

**Minimum time**:
the time for which the pilot must at least fly in an AAT. The task sheet of the contest gives it.

**Mode clock**:
the clock of an overlay. It can pause and, in a replay, run faster than real time.

**Next point**:
the task point to which the pilot flies, and the target of task navigation. Also called the navigation target of the task.

**NMEA**:
serial sentence protocol used by GPS and avionics devices, extended by vendors with proprietary `$P...` sentences.

**Normal mode**:
the live flight computer, which always runs.
_Avoid_: live mode

**Observation zone**:
the area at a task point that the glider must reach or cross, such as a line, a cylinder, or a keyhole. Only the start and the finish can have a line. Also called zone.

**OGN**:
Open Glider Network, crowd-sourced ground-station network for glider position tracking via FLARM. It is one of the sources of WeGlide Live.

**OpenAir**:
de-facto standard airspace text format.

**Overlay**:
a replay or demo mode, shown in place of normal mode while normal mode keeps running. At most one is shown.

**PMTiles**:
single-file, HTTP-range-readable tile archive format.

**Pinned target**:
a navigation target kept visible in a compact readout below the Situation Bar whenever it is not focused.

**Position jump**:
a confirmed change of position of the selected GPS that no glider can fly.

**Preset configuration**:
one state of the wing of an aircraft preset, such as 15 m tips, 18 m tips, or neo winglets, with its polar, masses, and limits.

**Preview**:
a new task point that the task editor shows in a leg before the pilot inserts it.

**Public folder**:
the folder on an Android phone with the finished IGC logs and debug recordings. Other apps, the user, and a computer can read and change it. The private folders have the files that Updraft still changes.
_Avoid_: shared folder, export folder

**QNE**:
standard pressure reference (1013.25 hPa). basis for flight levels.

**QNH**:
local sea-level pressure setting. makes the altimeter read altitude AMSL.

**Radio ID**:
the address with six hexadecimal digits that a FLARM device or a transponder of the aircraft transmits.

**Reach polygon**:
area reachable in glide from current position, terrain-aware.

**Release**:
the end of the launch, when the glider starts to fly free. On an aerotow or a winch launch, the rope leaves the glider.

**Remaining distance**:
the way from the glider to the center of the next point, and from there along the legs to the finish. In an AAT, it goes through the targets of the areas. It ends at the same place as the task distance.

**Removable equipment**:
items that the pilot can take out of the aircraft, such as a fin battery, an oxygen bottle, or the batteries of an electric engine. Each one is on board or not.

**Replay**:
the overlay that plays a recorded flight or a debug recording.

**Required speed**:
the speed that the pilot needs in an AAT to finish exactly at the end of the minimum time: the remaining distance divided by the time left. Before the start, it is the task distance divided by the minimum time.

**Revoked key**:
a key that Google no longer trusts, for example because it leaked. Google publishes a list with the serial numbers of the certificates of these keys. A signature with such a key is not valid.

**Route in flight**:
the route of an AAT on the map outside of the task editor. It goes through the scored places before the next point and through the targets from the next point on. After the finish, it goes through all scored places.

**Rule set**:
the rules that give the type of a task and the default observation zone of each task point: DAeC SWO, DMSt, FAI, or Grand Prix for a racing task, or those of an AAT.

**Scored place**:
the place in an area of an AAT that counts for the task distance after the finish. The scored places of all areas together give the longest distance, in the order of the areas and of the flight. Before the finish, they give the longest way to the target of the next area.

**Screen**:
a full-screen destination opened from Main Menu, such as Devices or Flight Review.

**Second person**:
the person in the second seat, such as a guest, a student, or an instructor.
_Avoid_: passenger, copilot

**Selection**:
the choice of another next point by the pilot, with **Fly here** or with the arrows of the task panel. Updraft remembers it with the UTC of the last recorded fix until the next flight recording.

**Signed IGC file**:
an IGC file with a signature and a certificate chain in its `G` records. They show that the file is unchanged, and that an official Updraft app wrote it on a phone with a locked bootloader and unchanged Android software.

**Signed text**:
the lines of an IGC file that its signature covers. Observers and other programs can add other lines after the flight.

**Situation Bar**:
the fixed Flight View region that normally shows the focused target and is temporarily replaced by the highest-priority warning.

**Speed of the last 60 minutes**:
the part of the way to the finish of a racing task that the glider covered in the last 60 minutes, divided by 60 minutes. A skipped point counts with the place at which the glider was closest to it. In an AAT, it is the growth of the covered distance in this time, divided by 60 minutes.

**SPP**:
Bluetooth Serial Port Profile (classic Bluetooth serial).

**Takeoff**:
the liftoff that starts a flight, and not the start of the ground roll.
_Avoid_: launch, which is the way into the air up to the release

**Takeoff mass**:
the mass of the active aircraft with everything on board. It includes the current water, so it also changes in flight.
_Avoid_: total mass, gross mass

**Target of an area**:
the place in an area of an AAT where the pilot plans to turn. The guidance, the remaining distance, the required speed, and the arrival height go through it. The time plan gives the place of an automatic target. When the glider flies deeper into the next area, the automatic target moves with it and stays at the best place. In German, its name is "Zielpunkt".

**Task**:
an ordered list of task points with its rules. Updraft stores several tasks, and one of them is the active task.

**Detected start**:
the last crossing of the start line or exit from the start zone while the start is the next point. The task begins when the pilot accepts it. Until then, the start stays the next point.

**Accepted start**:
a detected start from which the task begins. The pilot accepts it with a tap or with the selection of another point.

**Reached point**:
a task point that counts in the task progress and thus has a time. A message on the map shows each turnpoint, each area, and the finish that the glider reaches in flight.

**Skipped point**:
a task point without a time that comes before the next point or before a reached one. The next point itself is not skipped. The list of the points shows "Not reached" for it, or "No start" for the start.

**Task at takeoff**:
a copy of the active task from the moment of the takeoff. Updraft keeps it until the landing.

**Task distance**:
the sum of the legs between the centers of the points. In an AAT, the legs go through the targets of the areas before the start, and through the scored places after the finish. The last leg can end at the edge of the finish cylinder. It does not contain the way to the start.

**Task panel**:
the control sheet that shows the next point and the values of the active task in flight. Its arrows go to the previous and to the next point.

**Task point**:
one place of a task: the start, a turnpoint or an area, or the finish. It is a waypoint or a free point.

**Task progress**:
the reached task points and their times, derived from the flight recording, the route, the accepted starts, and the selections of the next point. Only the next point can be reached, or the point after it when the next point is a reached area. A goto does not change the progress.

**Task shape**:
the form of the route of a racing task, such as an out and return or a triangle. Updraft finds it from the places of the task points. An AAT has none.

**Task speed**:
the covered distance divided by the time since the start. After the finish, it is the task distance divided by the duration, or by the minimum time of an AAT when the duration is shorter.

**Time left**:
the minimum time of an AAT minus the time since the start. After the minimum time, the task panel shows the time since its end instead, for example "Minimum time +0:12".

**Time plan**:
the prediction that gives the targets of an AAT, so that the flight ends shortly after the minimum time. It uses the MacCready setting.

**Predicted finish**:
the local time at which the glider probably finishes the task. It uses the prediction of the time plan, also in a racing task. In the task panel, its name is "Finish", and "Ziel" in German.
_Avoid_: arrival time, ETA

**Time reserve**:
the time after the minimum time at which the time plan of an AAT ends. The pilot sets it on the Glide page of the settings. In German, its name is "Zeitreserve".

**Trail**:
the map rendering of the current flight recording. Also called snail trail.

**Flight track**:
the positions of one traffic target on its last flight today, from WeGlide and the traffic reports. It normally starts shortly before the takeoff. A traffic trail has only the last minutes.

**Traffic trail**:
the map rendering of the recent positions of one traffic target. "Trail" alone always means the trail of the own aircraft.

**Trim ballast**:
full pieces of ballast in one holder of the aircraft that correct the center of gravity. An aircraft can have several holders, for example in the nose and in the fin. This is not the water ballast.

**Values of the day**:
the values that the pilot sets for one flight, such as MC, bugs, the water in each tank, and the QNH. They do not belong to the aircraft.

**Vario**:
the total-energy vertical speed. It excludes altitude changes that come from airspeed changes. Also called compensated vario.
_Avoid_: TE vario

**Vertical speed**:
the rate of altitude change without energy compensation. Also called uncompensated vario.

**Waiting key**:
the key in the secure hardware of the phone that signs the next IGC file. Updraft creates it before the flight, because this can take about 20 s.

**Water dump**:
the estimated reduction of the water in the tanks while the pilot dumps it in flight. Updraft does not control the valves.

**Weather view**:
a zoomed-out view of the flight map that shows satellite images and rain instead of the flight data, opened by the Main Menu.
_Avoid_: weather overlay

**Weather layer**:
the satellite images or the rain in the weather view. The pilot can turn each one on and off.

**WeGlide Live**:
the service of WeGlide that sends the positions of gliders over the internet. OGN is only one of its sources. WeGlide Live does not tell the source of a position. The code and the stored setting use the name `ogn` for WeGlide Live.
_Avoid_: OGN, as the name of this service
