# Flight View

Status: Current behavior

The flight view keeps one MapLibre map mounted for the application session. It
shows the ownship position, imported airspace, and observed traffic. Other
application routes cover the map instead of replacing it.

## Map session

One shared map state stores the MapLibre instance, center, zoom, bearing, pitch,
and follow mode. The initial camera uses latitude `50.823`, longitude `6.186`,
zoom `11`, bearing `0`, and pitch `0`.

The current base map uses the OpenFreeMap Positron style. Updraft adds local
airspace data and live ownship and traffic layers after the MapLibre style and
Updraft sprite set are ready. The ownship symbol is above the traffic. It has the
same size at each zoom level. It is larger than the symbols of all traffic, so that
the pilot finds it quickly.

Opening the Main Menu, settings, the map inspection, or detail routes keeps the map
and camera state alive. A new application session creates a new map state.

## Ownship dead reckoning

The ownship symbol moves between received GPS positions while the ownship dead
reckoning setting is on. On each animation
frame, the frontend advances the symbol from the latest received position along
a circular arc. The arc uses the ground speed, track, and turn rate of that
position. It limits the turn rate to 30 °/s.

Dead reckoning starts when the frontend receives the position, because the
frontend clock and the GPS clock are not synchronized. It stops 1.5 seconds
later. The symbol then stays at its last position until the next position
arrives. A new position replaces the symbol position on the next animation frame.

In a [replay](replay.md), dead reckoning uses the clock of the replay, and only at 1x. During
a pause and at a higher speed, the symbol moves only to received positions.

The symbol does not move without a ground speed or track, below 2 m/s, or while
the GPS state is stale. Dead reckoning changes only the symbol and the follow
camera. The trail, infoboxes, navigation, and flight recording use the received
positions.

## Position follow mode

The map starts in follow mode. It also turns on at the start and at the end of a
[replay](replay.md). On each animation frame, follow mode centers the
map on the ownship symbol. The camera keeps the current zoom, bearing, and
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

## Flight infoboxes

The Flight View reserves space for ten read-only infoboxes. Their order is
Altitude, AGL, Ground speed, TAS, Bank angle, Vario, Netto, Wind speed, Wind
direction, and Average vario. Altitude uses the derived MSL altitude. AGL uses
the published height above terrain. TAS follows the fallback order in
[Flight data](flight-data.md#true-airspeed).

Portrait uses five columns and two rows below the map. Landscape uses two
columns and five rows on the right. Both layouts fill row by row. The map stays
mounted and resizes into the remaining space. Average vario uses the 20-second
value from [Flight data](flight-data.md#average-vario).
Tapping a cell has no action. Field replacement and page switching are not
implemented.

Altitude and speed values use whole numbers in the selected units. Vario and
Netto show one decimal, or whole numbers for ft/min, with a plus sign for
positive values. Wind direction uses whole degrees from 0 through 359. Bank
angle shows the unsigned magnitude with a left or right chevron. An angle that
rounds to zero shows both chevrons. Average vario uses the vario format.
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

The map inspector and the [control sheets](#control-sheets) hide the control, because they
cover this part of the map. The dump continues. The performance sheet has its own Stop
button.

## Map inspection

A normal map tap opens `/nearby/[latitude]/[longitude]`. The route stores each
coordinate with six decimal places. A marker shows the selected position on
the map. The map inspection shows as a sheet above the flight view, the map inspector. The sheet does not block map input outside the sheet, so a map
tap while the sheet is open selects a new position. A new selection replaces
the history entry of the route, so one Back returns to the map. Back and the
close button close the sheet. The close button and Navigate here add no history
entry, so a later Back does not open the sheet again. After a map tap, they go
back to the map entry. For a route that did not open from the map, the map
replaces the route entry.

The [airspace details](airspace.md#map-and-details) open in the same sheet. The
history is never deeper than the map, the results, and the details:

- The back button in the header and the system Back return to the results. The
  sheet keeps its height, and the results keep their scroll position and do not
  load again. A visit to another screen, such as the menu, resets the height and
  the scroll position, and the results load again.
- The close button returns to the map. A later Back opens neither the details
  nor the results.
- A map tap shows the results at the new position. Back then returns to the map.

Details from a direct URL or a reload do not know their previous entry. They
have no back button in the header, the system Back leaves them, and the map
replaces their entry when they close. A map tap puts the map below the new
results.

In portrait, the sheet is at the bottom and covers the infobox dock. It has
three fixed heights that do not depend on its content. Peek shows only the
header and the action bar. Half covers 55 % of the screen. Full stops 24 pixels
below the top safe area. The sheet opens at half, and a new selection at peek
opens it at half again. A tap on the grabber changes to the next height. A drag
anywhere on the sheet changes its height before the list scrolls. The list
scrolls only at full height, and a downward drag at the top of the list makes
the sheet smaller. The mouse wheel changes the height in the same way. In
landscape, the sheet is a full-height panel on the left, and its list always
scrolls.

The header shows the distance from the displayed ownship position, the terrain
elevation, and the arrival at the selected position. A distance of 10 or more in
the selected unit has no decimal. The true bearing and the
required L/D are smaller, on the right. The arrival and the required L/D use the
same calculation as the arrival of a navigation target to a map position. The
required L/D is the distance divided by the height above the terrain elevation
and the arrival reserve. Values above 99 show as "99+". At or below the reserve
height, no glide ratio reaches the position, so the L/D also shows "99+". The
arrival uses the status colors of the waypoint arrivals. A stale GPS position or
altitude shows the arrival and the L/D in grey. The app calculates the values
again when the ownship position or altitude changes. When the values do not fit
in one row, the bearing and the L/D hide first. If the row still does not fit,
the large values become smaller until they fit.

A dash replaces a value that is not available: all terrain values without
active terrain at the position, after a terrain read failure, or before the
first result, and the arrival and the L/D without a fused altitude. Without a GPS position, a notice replaces the
distance, the arrival, and the L/D. The elevation stays when terrain is
available. While the list is scrolled, the header shrinks to one row. Invalid
or non-finite route coordinates show an error.

The action bar has Navigate here and Pin. Navigate here sets the selected
position as the navigation target and closes the sheet. If the target cannot
be saved, the sheet stays open and shows an error. Pin does not close the
sheet.

The results show waypoints, airspaces, and traffic, in this order. A kind
without results has no section. One loading line shows until all results are
ready, so that no row moves while the user taps it. When nothing is at the
position, a placeholder shows.

The map inspector suspends follow mode. The nearby route moves the camera so that the
selected position is in the middle of the map area that the sheet does not cover. A
direct nearby URL also moves the camera. The
[airspace details](airspace.md#map-and-details) fit the camera to the airspace.
While the results are open and the sheet changes its height or the device
rotates, the camera keeps the position in the middle of that area, unless the
user dragged the map after the selection. At full height in portrait, the camera
does not move. The flight view does not show the Return to position control
while follow mode is suspended. When the user returns to the map, follow mode turns on again and the
camera moves back to the ownship as for Return to position. Follow mode stays
off if it was off before the sheet opened, or if the user dragged the
map in the meantime.

Airspace results come from a MapLibre hit layer at the selected coordinate. The
query waits for its own source and layer. It also waits until the map shows the
selected coordinate, because MapLibre finds only features on the visible map. It
does not wait for other sources or for camera and symbol animations, so the
results show while the map moves.

Traffic results come from the current targets and not from the map source. Each
move of the ownship can change the source data, so a slow device may never
finish loading the source.

Airspace results refresh when the catalog or the data of the map source changes.
A camera move does not refresh them. A source
error produces an empty result. Catalog changes invalidate old airspace detail
links. The traffic result keeps its initial target membership for the
lifetime of the map inspector at one position. Traffic updates refresh the retained
targets and mark removed targets unavailable.

The results link to waypoint, airspace, and traffic detail routes. Follow mode
stays suspended while a detail route is open. The waypoint and traffic details
cover the map. When the user goes back from them, the sheet shows again, the
results load again, and the camera moves to the selected position again.

## Control sheets

A control sheet shows a few controls above the flight view. The Main Menu shows
the current values and opens the sheets:

- `/performance`, the [performance sheet](#performance-sheet)
- `/qnh`, which changes the [QNH](settings.md#navigation) in steps of 1 hPa and
  5 hPa

Each change applies immediately.

The sheet is as high as its content. On a phone in landscape, it is a panel on
the left, and the infoboxes stay visible. On all other screens, it is at the
bottom center and covers the content below it.

The map continues to follow the ownship, also when a map inspection was open
before. The ownship stays in the middle of the map area that the sheet does not
cover. When follow mode is off, the map does not move. While the sheet is open,
the user cannot drag or zoom the map. A tap outside the sheet closes it and has
no other effect.

The sheet replaces the Main Menu in the history. The close button, a tap outside
the sheet, and the system Back return to the screen that opened the Main Menu:
the flight view or the map inspection. They return to the flight view when the
[water dump](#water-dump) on the map opened the performance sheet, and when the
user opened the Main Menu from another screen, such as the settings. For a
direct URL or a reload, the flight view replaces the entry on close.

### Performance sheet

The performance sheet changes MC, bugs, and the water. All three rows of the Main Menu
open the same sheet.

MC has a small and a large step in the [display unit](settings.md#display-units):
0.1 and 0.5 m/s, 0.2 and 1 kt, or 20 and 100 ft/min. Bugs has steps of 5 % and
stops at 50 %.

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
zoom, smart ownship offsets, flight-mode behavior, task navigation, terrain,
weather, or configurable map layers.
