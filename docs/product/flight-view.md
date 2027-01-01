# Flight View

Status: Current behavior

The flight view keeps one MapLibre map mounted for the application session. It
shows the ownship position, imported airspace, and observed traffic. Other
application routes cover the map instead of replacing it.

## Map session

One shared map state stores the MapLibre instance, center, zoom, bearing, pitch,
and follow mode. The initial camera uses latitude `50.823`, longitude `6.186`,
zoom `11`, bearing `0`, and pitch `0`.

The smallest zoom is 4. In Central Europe, a phone in portrait then shows about
1200 km from west to east. Below zoom 6, the map changes in these ways:

- The base map is the [world map](basemap.md#world-map) of Updraft.
- [Waypoints](waypoints.md#map-and-details) and their arrival heights are hidden. The task
  and the navigation target stay visible.
- The [airspaces](airspace.md#map-and-details) are thinner and paler.

The current base map uses the OpenFreeMap Positron style. Updraft adds local
airspace data and live ownship and traffic layers after the MapLibre style and
Updraft sprite set are ready. The ownship symbol is above the traffic. It has the
same size at each zoom level. It is larger than the symbols of all traffic, so that
the pilot finds it quickly.

These parts of the map have a fixed order, from bottom to top:

1. The [flight track](traffic.md#flight-track) of the open traffic target
2. Lines of the [distance circles](#distance-circles)
3. Airspaces
4. [Zones](tasks.md#zones) of the task, the [lines of equal distance](tasks.md#line-of-equal-distance) of an AAT, the
   route, and the marks of the automatic [targets](tasks.md#route-in-flight)
5. Target marker and course line
6. Takeoff, hours, and arrows on the [route](traffic.md#route-of-the-flight) of the open traffic target
7. Line to the [open traffic target](traffic.md#open-target-on-the-map)
8. Traffic trails
9. Own trail
10. Labels of the distance circles
11. Ring of the open traffic target
12. Waypoints and old traffic targets
13. Marks of the [manual targets](tasks.md#manual-targets) and of the target of the
    [open area](map-inspector.md#area-details), so that no waypoint covers them
14. All other traffic targets
15. Label of the open traffic target
16. Ownship symbol
17. [Labels of the task](tasks.md#labels-on-the-map), only while the task editor is open

The order does not depend on when a part appears. The course line and the
line to the open traffic target are below the own trail, because the colors of the trail show
the climb while the pilot circles. The labels of the distance circles are above the airspaces
and the trails, because a line across the text would hide the number.

Opening the Main Menu, settings, the map inspection, the task editor, or detail routes
keeps the map and camera state alive. A new application session creates a new map state.

## Ownship dead reckoning

The ownship symbol moves between received GPS positions while the ownship dead
reckoning setting is on. On each
[frame of the map](#frame-rate), the frontend advances the symbol from the latest received position along
a circular arc. The arc uses the ground speed, track, and turn rate of that
position. It limits the turn rate to 30 °/s.

Dead reckoning starts when the frontend receives the position, because the
frontend clock and the GPS clock are not synchronized. It stops 1.5 seconds
later. The symbol then stays at its last position until the next position
arrives. A new position replaces the symbol position on the next frame of the map.

In a [replay](replay.md), dead reckoning uses the clock of the replay, and only at 1x. During
a pause and at a higher speed, the symbol moves only to received positions.

The symbol does not move without a ground speed or track, below 2 m/s, or while
the GPS state is stale. Dead reckoning changes only the symbol, the distance
circles, and the follow camera. The trail, infoboxes, navigation, and flight recording use the received
positions.

## Frame rate

The map renders at most 30 frames per second while only data and the movement of the ownship change
it. The map frames are the largest part of the battery use of the flight view. With this limit, the
battery current of a Galaxy S23 with a 120 Hz display is about 40% lower, and the movement still
looks smooth.

The map uses the full frame rate of the display during gestures and camera animations, which
include the return to the ownship. It also does so for one second after the last touch, mouse, or
wheel event on the map, so that the map responds without a delay.

## Position follow mode

The map starts in follow mode. It also turns on at the start and at the end of a
[replay](replay.md). If the [map inspector](map-inspector.md#follow-mode-and-camera) is
open at that time, follow mode turns on when it closes. On each [frame of the map](#frame-rate), follow
mode centers the map on the ownship symbol. The camera keeps the current zoom, bearing, and
pitch. Zoom, rotation, and pitch gestures do not interrupt this. While gesture
inertia or an animation moves the map, follow mode does not change the camera.
It centers the map again when the movement ends. Scroll zoom and touch zoom keep
the map center while follow mode is on.

The map draws the ownship symbol and the camera movement in the same frame, so
the symbol stays in the center without a visible offset. This also applies while
the camera returns to the ownship, and at any speed of the ownship. A MapLibre
symbol layer cannot do this, because MapLibre updates its data in a worker, and
the symbol then appears one or more frames after the camera. Updraft therefore
draws the symbol in a
[custom layer](../../frontend/src/lib/map/ownship-layer.ts). A symbol layer is
preferable when MapLibre can move a symbol without this delay.

Dragging the map stops follow mode. The two-finger pan of a pinch zoom does not
stop it. The flight view then shows the Return to position control. This
control stops the active camera movement and enables follow mode. The camera
then moves from its current center to the moving ownship symbol in 300
milliseconds. If no position is available, the map waits for the next valid
position.

Zoom, bearing, and pitch changes do not stop follow mode.

## Distance circles

Circles around the ownship symbol show how far away an airspace, an airfield, or another
glider is. The map has no other scale.

- The circles are at 0.5, 1, 2, 5, 10, 20, 50, 100, 200, and 500 in the selected
  [distance unit](settings.md#display-units).
- A circle shows when its radius on the screen is 60 pixels or more. A zoom only adds or
  removes circles, so a visible circle never changes its distance.
- The lines are thin and gray, so that they do not look like an airspace or a task cylinder.

Each circle has a label with its distance and unit at the top of the circle on the screen. When
a sheet, the safe area, or the edge of the map hides this point, the label moves along the
circle to the nearest visible point. When both sides are equally near, it moves to the left,
away from the Main Menu control. A circle has no label when its visible part has no space for
one.

The circles stay at the ownship when the pilot pans the map. Circles around the map center
would not show the distance from the ownship. Far away from the ownship, there is often no
circle in view. The [map inspector](map-inspector.md#header) shows the distance of a tapped
position there.

The lines and the labels move together with the [dead-reckoned](#ownship-dead-reckoning) symbol
and the map, in the same frame. While the map follows the ownship, they stay still on the screen.

The [weather view](weather.md#distance-circles) also shows the circles. The map shows no circles
without a position and in the [task editor](tasks.md#task-editor), where the distance from the
ownship is often not relevant. The [map settings](settings.md#map-settings) turn the circles on or
off.

## Flight infoboxes

The Flight View reserves space for ten read-only infoboxes. Their order is
Altitude, AGL, Ground speed, TAS, MC, Vario, Netto, Wind speed, Wind
direction, and Average vario. Altitude uses the derived MSL altitude. AGL uses
the published height above terrain. TAS follows the fallback order in
[Flight data](flight-data.md#true-airspeed).

Portrait uses five columns and two rows below the map. Landscape uses two
columns and five rows on the right. Both layouts fill row by row. The map stays
mounted and resizes into the remaining space. Average vario uses the 20-second
value from [Flight data](flight-data.md#average-vario). In portrait, MC is directly above it,
so the pilot can compare the two values in a climb.
Tapping a cell has no action. Field replacement and page switching are not
implemented.

Altitude and speed values use whole numbers in the selected units. Vario and
Netto show one decimal, or whole numbers for ft/min, with a plus sign for
positive values. Wind direction uses whole degrees from 0 through 359. Average
vario uses the vario format. MC has the same number of decimals, but no plus sign.
Its label shows what sets it: "MC manual", "MC climbs", or "MC glide" for the
final glide. See [Automatic
MacCready](automatic-maccready.md).
Formatting follows the selected locale.

Stale values retain their units and use the stale-value color. Missing values
show a dash without a unit. Longer values use smaller type to fit the cell.

The dock surface extends to the screen edges. Portrait adds the bottom safe
inset to its height and protects content with the left and right insets.
Landscape adds the right inset to its width and protects content with the top
and bottom insets. The map controls use only the insets for edges that still
touch the screen, so the dock and controls do not apply the same inset twice.

## Water dump

During a [water dump](#performance-sheet), a control at the bottom center of the map shows
the water in all tanks, the remaining time, and Stop. A tap on Stop stops the dump. A tap
anywhere else on the control opens the [performance sheet](#performance-sheet), and Back
returns to the map. The total includes the water in tanks that a dump does not reduce.

The map inspector, the [task editor](tasks.md#task-editor), and the
[control sheets](#control-sheets) hide the control, because they cover this part of the map.
The dump continues. The performance sheet has its own Stop button.

## Detected start

When Updraft detects a [start of the task](tasks.md#start), a bar at the bottom of the map shows "Start detected",
the time of the start in local time, and the buttons **Ignore** and **Accept**. The bar stays until the pilot
answers, the glider can start again, or one of the conditions for the bar ends. There is no timeout. It covers
neither the target bar nor the infoboxes, and the map around it still takes taps and drags.

When the start was above the [limits of the task](tasks.md#limits-of-the-start), the bar shows each problem in the
caution color, for example "30 m too high · 12 km/h too fast". The pilot can still accept the start. The problem with the
speed appears about 8 seconds after the start. The bar then grows upward and the buttons keep their place, so that this
does not cause a wrong tap.

- In a [replay](replay.md), the bar is above the replay bar.
- Beside the Return to position control, the bar is narrower.
- During a water dump, the bar is above the control for the dump.
- The map inspector, the weather view, the task editor, and the control sheets hide the bar. It shows again after
  that.

The bar ignores taps for 600 ms after it opens, after each tap, and after each new start. A tap for the earlier
start then does not accept the new one. During a
[seek](replay.md#seek) in a replay, the buttons have no effect, because the last start can change. A failed change
shows an error in the bar.

## Reached point

When the glider reaches a turnpoint, an area, or the finish of the task in flight, a message at the bottom of the map
shows it for 10 seconds:

- "Turnpoint 1 reached", or "Area 1 reached" in an AAT.
- "Finish 16:20 · 98 km/h" with the time of the finish in local time and the [task speed](tasks.md#task-panel) of the
  complete task. A task without a start has no speed.
- "30 m too low" in the caution color below the text for the finish, when the glider was
  [below the minimum finish height](tasks.md#height-at-the-finish). The finish still counts.

A new message replaces the earlier one. When several points count at the same moment, the message shows only the last
one. The message also shows while the pilot flies to another target, because the task still
[counts](tasks.md#progress) its points.

There is no message in these cases:

- **Start:** the [bar](#detected-start) shows each start that the pilot can accept. A start that
  [counts at once](tasks.md#progress) shows only in the list of the points.
- **Action of the pilot:** an accepted start, a selection of the next point, a route change, or another opened task can
  count points that the glider reached earlier. The [list of the points](tasks.md#points) shows them.
- **Restart of the app, and start, end, or [seek](replay.md#seek) of a replay:** the points are not new.

The message is above the bar for a detected start and above the replay bar. The sheets that hide the bar also hide the
message, and its time continues. A message can thus end before the pilot sees it.

## Detected engine run

When Updraft confirms an [engine run](flight-state.md) after the release, a bar at the bottom of the map asks the
pilot whether it is one. Other noise, such as open vents, can also show as an engine run. The bar shows the start of
the run in local time, and also the stop when the engine stopped, above the buttons **No** and **Yes**:

- **Yes:** the bar closes, and the engine run counts.
- **No answer:** after 1 minute, the bar closes, and the engine run counts. The background of **Yes** fills during
  this time.
- **No:** Updraft removes the engine run, as **Remove** in the
  [engine run details](map-inspector.md#engine-run-details) does. The bar then offers **Undo** for 10 seconds. The
  undo shows the question again, with a new minute for the answer.

An answer applies only to one engine run. The next one asks again and replaces an open question, and the earlier run
then counts. After **Yes** or no answer, the pilot can still remove the run in its details.

There is no question in these cases:

- **Launch and ground:** the pilot cannot reject a self-launch, and noise during an aerotow or on the ground is not a
  part of the free flight. When the release is unknown, for example after a gap in the positions, Updraft asks about
  each engine run after the takeoff.
- **Aircraft without an engine:** Updraft [ignores](settings.md#map-settings) its engine runs.
- **Replay:** the start and the end of a [replay](replay.md) also close an open question.
- **Restart of the app:** an engine run from before the restart counts without a question.

The sheets that hide the bar for a [detected start](#detected-start) also hide this bar, and its time continues. When
both bars show, the one for the engine run is above. A removal or an undo in the engine run details also changes an
open bar. The bar ignores taps for 600 ms after it opens, after each tap, and after each new question or undo.

## Debug panel

The debug panel shows developers the values that no infobox shows directly:

- the zoom and the center of the map
- the position, the fix time, and the altitude of the selected GPS
- the pressure altitude and the terrain elevation
- the raw vertical speed, the smoothed vertical speed, and the relative vario
- the derived airspeed and the heading

A switch on the [Developer page](settings.md#developer-mode) turns the panel on and off. The
`D` key changes the same saved switch while the Flight View shows. Both have an effect only
in developer mode.

The panel is at the top left of the map, inside the safe area and beside the Main Menu
control. It has one column of values in portrait and two in landscape. It has no controls,
and a tap on it reaches the map below it. Its labels are always in English.

The weather view, the map inspector, the task editor, the control sheets, and all other
pages hide the panel, and the `D` key then has no effect.

## Map inspection

A normal map tap opens the [map inspector](map-inspector.md), a sheet above the flight view.

## Control sheets

A control sheet shows a few controls above the flight view. The Main Menu opens the
sheets. It also shows the current values of the first two:

- `/performance`, the [performance sheet](#performance-sheet)
- `/qnh`, which changes the [QNH](settings.md#navigation) in steps of 1 hPa and
  5 hPa
- `/task-panel`, the [task panel](tasks.md#task-panel). The target bar and a task pin also open it.

Each change applies immediately.

The sheet is as high as its content. On a phone in landscape, it is a panel on
the left, and the infoboxes stay visible. On all other screens, it is at the
bottom center and covers the content below it.

The map continues to follow the ownship, also when a map inspection was open
before. The ownship stays in the middle of the map area that the sheet does not
cover. When follow mode is off, the map does not move. While the sheet is open,
the user cannot drag or zoom the map. A tap outside the sheet closes it and has
no other effect. For 600 ms after the sheet opens, such a tap does nothing, so that the
second tap of a double tap does not close it.

The sheet replaces the Main Menu in the history. The close button, a tap outside
the sheet, and the system Back return to the screen that opened the Main Menu:
the flight view or the map inspection. They return to the flight view when the
[water dump](#water-dump) on the map opened the performance sheet, and when the
back arrow of another screen opened a Main Menu that was not open before. When the target bar or a
pin opened the task panel, they return to the screen with this bar: the flight view or the map
inspection. For a direct URL or a reload, the flight view replaces the entry on close.

### Performance sheet

The performance sheet changes MC, bugs, and the water. All three rows of the Main Menu
open the same sheet.

MC has a small and a large step in the [display unit](settings.md#display-units):
0.1 and 0.5 m/s, 0.2 and 1 kt, or 20 and 100 ft/min. Bugs has steps of 5 % and
stops at 50 %. A step of MC begins at the shown value and turns the [automatic
mode](automatic-maccready.md) off. A tap on the value turns it on or off. The tile of the
value is blue with the word "Auto" while the mode is on. Otherwise, it is gray with the
word "Manual".

The header shows three figures instead of a title. They follow each change:

- **STF:** the MacCready speed to fly in still air
- **L/D:** the glide ratio at this speed in still air
- **Load:** the wing loading. Its mass is the [takeoff
  mass](flight-setup.md#takeoff-mass). Without a takeoff mass, it is the reference mass
  of the polar plus the water.

The core calculates them with the polar of the active configuration. A dash
replaces each figure without a polar, but a known takeoff mass still gives the wing
loading. Without a wing area, a dash replaces only the wing loading.

The water bar shows the water in all tanks together. The pilot drags it to change the
total. The drag is relative to its start, so a tap changes nothing:

- The ratio between the tanks stays the same. When a tank is full, the rest goes to
  the other tanks in their ratio.
- Empty tanks fill to the same share of their capacity. If only some tanks are empty,
  they get water after all other tanks are full.
- Each step of a drag uses the water at the start of the drag. A drag to empty or full
  and back therefore restores the ratio. After the release at empty or full, the old
  ratio is lost.

**Each tank** shows a bar for each tank, with a button on each side for small
corrections. The button shows only with two or more tanks. The step depends on the
capacity of the tank:

| Capacity | Step in L | Step in US gal |
| --- | --- | --- |
| 10 L or less | 0.5 | 0.1 |
| More than 10 L | 1 | 0.2 |

When the pilot holds a button, the amount keeps changing in these steps, and after about
1.5 seconds faster. It stops at empty or full, and when the finger leaves the button.

A drag changes a tank of 10 L or less in steps of 0.1 L, and a larger tank in steps of
1 L. With US gallons, the steps are always 0.1 US gal.

**Dump** starts a [water dump](../../CONTEXT.md). It shows the time until the last tank
is empty, rounded up to full seconds. During a dump, the button is **Stop**. The pilot
operates the valves, because Updraft does not control them:

- Each tank with a [dump time](aircraft.md#water-ballast) loses water at the rate that
  empties a full tank in this time. The water in all other tanks stays the same. A tank
  that can dump but has no known dump time also keeps its water.
- The water changes once per second. The figures in the header, the arrival heights,
  and netto follow.
- The pilot can correct the water during a dump. The dump continues from the new amount.
- After a change of the configuration or its tanks, the dump continues with the new tanks
  and their dump times.
- The dump ends when the last tank with a dump time is empty, when another aircraft
  becomes active, with a new flight, and when Updraft restarts. The water then keeps its
  last amount, except that a new flight empties all tanks.

The button is disabled if all tanks with a dump time are empty. It is hidden if no tank
has a dump time.

The sheet and the Main Menu hide the water if the active configuration has no tanks, or
if Updraft does not know its tanks.

While the content is scrolled, the header is lower and hides the names of the
figures, except L/D, because this figure has no unit.

## Goto navigation

The target bar reserves space above the map when a primary target is active.
Waypoint details, map inspection, and traffic details can select a target.
See [Goto navigation](navigation.md) for target lifetime and guidance rules.
[Pinned targets](pinned-targets.md) appear below the primary target in a
scrollable panel. They remain independent of primary navigation.

## Excluded behavior

The current flight view does not include map orientation policy, automatic
zoom, smart ownship offsets, flight-mode behavior, task navigation, terrain, or
configurable map layers. The [weather view](weather.md) replaces the flight data on the map.
The [task editor](tasks.md#task-editor) keeps this data, but it hides the distance circles,
the infoboxes, the target bar, and the map controls.
