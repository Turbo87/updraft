# Map inspector

Status: Current behavior

A normal map tap opens `/nearby/[latitude]/[longitude]`. The route stores each
coordinate with six decimal places. A marker shows the selected position on the
map. The map inspector is a sheet above the flight view. The sheet does not
block map input outside the sheet, so a map tap while the sheet is open selects
a new position. Only the [area details](#area-details) use some taps themselves. A new selection replaces the history entry of the route, so one
Back returns to the map. Back and the close button close the sheet. The close
button and Navigate here add no history entry, so a later Back does not open the
sheet again. After a map tap, they go back to the map entry. For a route that
did not open from the map, the map replaces the route entry.

## Navigation between results and details

The [airspace details](airspace.md#map-and-details), the
[traffic details](traffic.md#inspection-and-details), the
[engine run details](#engine-run-details), and the [area details](#area-details) open in the same sheet. From the
map, the history is never deeper than the map, the results, and the details:

- The back button in the header and the system Back return to the results. The
  sheet keeps its height, and the results keep their scroll position and do not
  load again. A visit to another screen, such as the menu, resets the height and
  the scroll position, and the results load again.
- The close button returns to the map. A later Back opens neither the details
  nor the results.
- A map tap shows the results at the new position. Back then returns to the map.

The traffic details also open from the Navigation page. They then have no back button
in the header, and the system Back returns to that page. The map replaces their entry
when they close, so a later Back also returns to that page.

The area details also open from the [task panel](tasks.md#task-panel). They take the place of the panel, so Back and the
close button return to the map. When the panel opened above the results or the details, the area details open as from
there. The results then stay below them, and other details close.

Details from a direct URL or a reload do not know their previous entry. They
have no back button in the header, the system Back leaves them, and the map
replaces their entry when they close. A map tap puts the map below the new
results.

## Sheet heights

In portrait, the sheet is at the bottom center and covers the infobox dock. It is
at most 34rem wide, so a part of the dock stays visible on each side on a tablet.
The sheet has three fixed heights that do not depend on its content. Peek shows
only the header and the action bar. Half covers 55 % of the screen. Full stops 24 pixels
below the top safe area. The sheet opens at half, and a new selection at peek
opens it at half again. A tap on the grabber changes to the next height. A drag
anywhere on the sheet changes its height before the list scrolls. The list
scrolls only at full height, and a downward drag at the top of the list makes
the sheet smaller. The mouse wheel changes the height in the same way. In
landscape, the sheet is a full-height panel on the left, and its list always
scrolls.

## Header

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

## Action bar

The action bar has Navigate here and Pin. Navigate here sets the selected
position as the navigation target and closes the sheet. If the target cannot
be saved, the sheet stays open and shows an error. Pin does not close the
sheet.

## Results

The results show the areas of the open [task](tasks.md), engine runs, waypoints, airspaces, and traffic, in this
order. A kind without results has no section. One loading line shows until all results are
ready, so that no row moves while the user taps it. A traffic row shows a
[buddy](traffic.md#buddies) with a ring around the symbol. An engine run row shows the start and
the duration of the run. An area row shows the number, the name, and the zone of the area. When nothing is at the position, a placeholder shows.

## Engine run details

The details show the start, the stop, the duration, and the altitude change of a confirmed
[engine run](flight-state.md). The times are local times. While the engine runs, a dash replaces the
stop, and the duration and the altitude change go up to the newest sample of the flight recording. A
dash replaces the altitude change when the altitude at the start or at the end is missing.

The sheet is only as high as its content and has no fixed heights, so the run stays visible on the map.
The details also open in a replay. When the flight recording does not have the run any more, for example
after a [seek](replay.md#seek) or a change to an aircraft without an engine, the sheet shows that the run
is no longer available.

**Remove** is for a false engine run, for example from open vents. It has no confirmation. The climb during
the run then counts for the [climb average](automatic-maccready.md#climb-average). The
[trail](settings.md#map-settings), the results, the [contest scores](contest-scores.md#engine-runs), and the
[altitude graph](replay.md#altitude-graph) of a replay then ignore the run:

- **Undo:** the details stay open and show a button to undo this. When the details close, the removal is
  final, because the map no longer shows a marker that opens the run. Only an open
  [question about this run](flight-view.md#detected-engine-run) still offers the undo for a short time.
- **One run:** the removal applies only to this run and not to later ones. It also applies to a run whose
  engine still runs.
- **Restart:** the removal stays after a restart, until a [new recording](flight-recording.md#recording)
  starts.
- **Replay:** the removal also stays after a seek, but only until the replay ends. The next replay of the
  same file shows the run again.
- **Self-launch:** its details have no **Remove**.
- **IGC file:** the removal does not change the [`ENL` values](igc-log.md#engine-noise-level) in the file.

The buttons ignore taps for 600 ms after the details open and after each change, so that an accidental
second tap has no effect.

## Area details

The details show an area of an assigned area task (AAT). The pilot sees the effect of its [target](tasks.md#targets) on
the rest of the task and can move the target. The sheet is only as high as its content and has no fixed heights. In
portrait, it covers the infoboxes, as each sheet does.

- **Map:** it shows the complete area. The target has a ring, and the marker of the selected position is hidden.
- **Values:** the time left, the remaining distance, and the required speed of the [task panel](tasks.md#task-panel).
  Before the start, these are the minimum time, the task distance, and the required speed.
- **Automatic** and **Fixed:** this switch tells whether the target is automatic or
  [manual](tasks.md#manual-targets). "Fixed" keeps the target at its present place. "Automatic" gives it back to the
  [time plan](tasks.md#time-plan). During a [seek](replay.md#seek) in a replay, the switch, a drag of the target, and a tap
  in the area have no effect.
- **Drag of the target:** the pilot [drags](#drag-of-the-target) the target to another place in the area.
- **Tap on the map:** a tap in the area moves the target to this place and makes it manual. It counts at once, without a
  confirmation, and the map does not move. The target does not snap to a waypoint. A tap up to 24 pixels outside of the
  area moves the target to the nearest place at its edge. Each other tap outside of the area selects a new position. A tap
  on the mark of the target has no effect.
- **Arrows:** they open the details of the previous and of the next area. They go only to areas with a target, so not to
  an area before the next point. They do not change the next point, unlike the arrows of the task panel.
- **Area before the next point:** it has no target any more. The switch, the arrows, and the ring are hidden. The values
  for the rest of the task stay. After the finish, there are no values either. The details stay open when the next point
  goes past the area.
- **Missing area:** when the open task does not have the area any more, the sheet tells this.

### Drag of the target

A drag of the mark moves the target and makes it manual. The finger can also be beside the mark, within 24 pixels of its
middle. A drag that begins at another place moves the map. The gestures are those of the
[task editor](tasks.md#drag-on-the-map): a drag starts after a way of 8 pixels, the target rises to 56 pixels above the
finger in the next 32 pixels, and the map moves while the finger is near an edge.

- **Place:** the target stays in the area. While the finger is outside, the target is at the nearest place at the edge. It
  does not snap to a waypoint.
- **Values:** the route, the course line, the target bar, and the values in the sheet are always those after a drop at this
  place, also while the glider flies on. The automatic targets of the other areas move too, because they
  [share](tasks.md#time-plan) the changed time. The remaining distance and the required speed thus hardly change while the
  other areas can balance the change.
- **Drop:** it counts at once, without a confirmation, and the map does not move. Unlike a free point of the task editor,
  the target also moves after a short drag.
- **Cancel:** a second finger, a rotation of the screen, a system gesture, the system Back, or a change to another app puts
  the target back. The same applies when the next point goes past the area, and at the start of a seek.

### Accidental taps

Some taps have no effect, because they are probably accidents:

- The switch, the arrows, and the map ignore taps for 600 ms after the details open, after an arrow or the switch, and after the area
  loses its target. This is for a second tap in turbulence.
- A tap that stops a moving map does not move the target. The map then goes on to show the complete area, unless the pilot
  moved the map.
- A double tap does not zoom the map.

### After a change

After a change of the target and after the start of a drag, the map also stays in place when the sheet changes its size. This
also applies after a canceled drag. A change that fails shows an error in the sheet.

## Follow mode and camera

The map inspector suspends follow mode. The nearby route moves the camera so that the
selected position is in the middle of the map area that the sheet does not cover. A
direct nearby URL also moves the camera. The
[airspace details](airspace.md#map-and-details) fit the camera to the airspace.
The [traffic details](traffic.md#open-target-on-the-map) fit it to the target and the
ownship, or to the [whole flight](traffic.md#whole-flight) of the target. They hide the marker
of the selected position, because the target moves. The
[engine run details](#engine-run-details) fit it to the part of the run that the
[trail](settings.md#map-settings) shows. The [area details](#area-details) fit it to the area.
While the results are open and the sheet changes its height or the device
rotates, the camera keeps the position in the middle of that area, unless the
user dragged the map after the selection. At full height in portrait, the camera
does not move. The flight view does not show the Return to position control
while follow mode is suspended. When the user returns to the map, follow mode turns on again and the
camera moves back to the ownship as for Return to position. Follow mode stays
off if it was off before the sheet opened, or if the user dragged the
map in the meantime.

Follow mode also stays suspended when a replay ends while the sheet is open. The results and
the airspace details keep their camera, although the ownship is then in another place. When
the user returns to the map, follow mode turns on, also if it was off before the end of the
replay. It stays off only if the user dragged the map after the end of the replay.

The results link to area, engine run, waypoint, airspace, and traffic detail routes. Follow mode
stays suspended while a detail route is open. The waypoint details cover the map.
When the user goes back from them, the sheet shows again, the results load again, and
the camera moves to the selected position again.

## Sources of the results

The results do not depend on the rendered map, so they do not wait for the camera,
the map tiles, or the map sources.

The backend finds the airspaces and the waypoints. An airspace matches when it
contains the selected position. A waypoint matches within 24 pixels of the position.
Traffic results come from the current targets and match within the same radius. The
zoom at the time of the selection converts the 24 pixels to a ground distance. A later
pan or zoom keeps the results. The distance is for a map without tilt.

Below zoom 6, the map shows no waypoints. The radius for waypoints then stays at the
distance of zoom 6, which is about 19 km at a latitude of 50 degrees. At zoom 4, it would
otherwise be about 75 km. The radius for traffic is always 24 pixels, because the map shows
traffic at each zoom.

An area matches when it contains the selected position. The frontend finds the areas in the open task, so they follow each
change of it.

An engine run matches when its start marker or its stop marker is within 24 pixels of the
position. The markers count at the place where the map shows them, also with
[trail drift compensation](settings.md#map-settings). Below zoom 10, the map shows no markers, so the
results have no engine runs. The results keep the found runs while the markers move with the wind. They
show the stop of a run when the engine stops, and they lose a run that the flight recording does not have
any more, for example after a seek or at the end of a replay.

The airspace and waypoint results load again when one of the two catalogs changes.
After a failed search, the waypoint section shows an error and the airspace section
does not show. Catalog changes invalidate old airspace detail links.

The traffic result keeps its initial target membership for the lifetime of the map
inspector at one position. Traffic updates refresh the retained targets and mark
removed targets unavailable. When a replay ends, the inspector finds the traffic at the
position again, because the targets of the replay have no relation to the live traffic.
