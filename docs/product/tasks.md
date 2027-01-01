# Ordered tasks

Status: Current behavior

Updraft stores several tasks across restarts. One of them is open, and this is the active task: Updraft guides
along it, and the [IGC file](igc-log.md#task) declares it. A task is an ordered list of points. Each point is
the snapshot of a waypoint, or a free point, which has only coordinates. The first point is the start, the
last is the finish, and intermediate points are turnpoints. In an AAT, the app calls them areas. A task is
closed when it has at least three points and its start and finish are at the same place. Each point has an
[observation zone](#zones) that comes from the rules of the task. The zone tells when Updraft
[counts](#progress) the point. A task with fewer than two points has no progress and no navigation target.

## Planning and navigation

The [task editor](#task-editor) searches the enabled waypoint data. Add points, change their
order, or remove them. The map displays the route and the [zone](#zones) of each point, also outside of the
editor. The route goes through the centers of the points. Outside of the editor, the route of an AAT is the
[route in flight](#route-in-flight).

The editor and the map show each change at once, also when the pilot is faster than the core.
It sends the changes one after the other, in the order of the pilot. Each change contains the ID of the
task, so that a late change cannot reach another task. When the core
rejects a change, the editor drops the later ones. It then shows the task of the
core again with an error text. When a replay starts or ends, the editor also drops the
changes that it has not sent yet, because they belong to the other task.

**Fly here** in the [details of a point](#points) makes this point the navigation target of the task
and selects task guidance as primary navigation. An edit does not change the primary navigation
target, except when the task gets its [second point](#navigation-target) or has fewer than two points
after it. The pilot can skip ahead or return to an earlier point. A separate goto does not change the
task. Returning primary navigation to the task follows its navigation target.

The [Navigation page](navigation.md#selection-and-display) pins the task. The guidance of the
pin follows the navigation target. The Navigation page shows the task once: as the current target,
otherwise as a pin, otherwise as its dedicated entry. The task never enters
recent goto history.

## Zones

The task has one of five rule sets. The rule set gives the type of the task and the zone of each point. Four
rule sets are for a racing task and differ only in the zones. The first task is a racing task with the zones
of the German contest rules.

| Type | Default zones | Start | Turnpoint | Finish |
| --- | --- | --- | --- | --- |
| Racing | DAeC SWO | Line 20 km | 10 km Keyhole | Cylinder 5 km |
| Racing | DMSt | Cylinder 1 km | Open Keyhole | Cylinder 1 km |
| Racing | FAI | Line 1 km | Open Keyhole | Line 1 km |
| Racing | Grand Prix | Line 5 km | Cylinder 500 m | Line 500 m |
| AAT | | Line 20 km | Cylinder 20 km | Cylinder 5 km |

The value of a line is its complete length, with one half to each side of the point. The value of a cylinder
is its radius. The [distances](#distances) of DAeC SWO and AAT end at the edge of the finish cylinder, because the
German contest rules subtract its radius. Those of DMSt end at its center.

- **DAeC SWO** has the values of the German contest rules
  ([SWO 2026](https://www.daec.de/media/files/2026/Segelflug/Regelwerke/SWO2026.pdf)). The rules permit a
  shorter start line and a larger finish cylinder.
- **AAT** also has the start and the finish of these rules. The rules give no size for the areas, and 20 km is
  only the most common radius.
- **DMSt** and **FAI** have fixed values in their rules.
- **Grand Prix** has the values of the FAI Sailplane Grand Prix. Another contest can use other values.

For DAeC SWO, AAT, and Grand Prix, the pilot must compare the values with the task sheet of the contest. The app
does not tell this. The pilot can change the [zone of each point](#zone-page).

The list and the details of a point name the zone:

- "Line 20 km" with the complete length of the line
- "Cylinder 5 km" with the radius of the cylinder
- "10 km Keyhole" for a sector of 90° with a radius of 10 km, together with a cylinder of 500 m. It is the
  turnpoint of the German contest rules.
- "Open Keyhole" for a sector of 90° without an outer limit, together with a cylinder of 500 m. It is the
  turnpoint of the DMSt and FAI rules.
- "Custom Keyhole" for another sector of 90° that has a cylinder around the point
- "Custom Zone" for all other zones

The sizes are always in m or km, also with another distance unit in the
[settings](settings.md#display-units), because the rules use these units.

In flight, the [progress](#progress) and the [navigation target](#navigation-target) use the zones that the
map shows. The guidance goes to the center of each point, but in an AAT to the [target](#targets) of the area.

The legs give the direction of a zone, unless it has a [fixed direction](#zone-page). A drag of a point thus
also turns the zones of its neighbors:

- The start line is at a right angle to the first leg.
- A keyhole points away from both legs. When both legs are in a straight line, the rules give no side, and
  the keyhole points to the left of the course. Near a straight line, a small move of a point can thus turn
  the keyhole to the other side.
- A neighbor at the same place gives no direction. The next point behind it then counts.
- Without another place in the task, the map shows no start line, and a keyhole has only its cylinder.

The map shows a cylinder and a keyhole with an outline and a light fill. A keyhole has one outline. The
outlines use the WGS84 ellipsoid. While the [details](#points) of a point are open, its zone has a thicker
line, and a cylinder and a keyhole have a stronger fill. In a closed task, this tells the start line and the
finish cylinder apart.

Outside of the task editor, the zone of the [next point](#navigation-target) has the thicker line, but the light
fill. The map thus stays readable in a large zone. This also applies while the pilot flies to another target.
Without a next point, for example after the finish, no zone has a thicker line.

A sector without an outer limit, such as the Open Keyhole, fades out over 10 km beyond its cylinder. It has
no outer line, because the zone does not end there. On a map that shows a task of several hundred
kilometers, the circles of the points cover the sectors until the pilot zooms in.

### Zone of a point

A point can have a zone of its own, which replaces the zone of the rule set for this point. The map, the
list, and the details show it. The task file stores it. The pilot changes it on the [zone page](#zone-page).

A point keeps its zone after a drag, after **Replace**, and in a new order. The zone of the rule set comes
back when the point becomes a start, a turnpoint, or a finish and was not one before. For example, a new
finish makes a turnpoint of the old one. The map shows this already during a drag. An undo brings the own
zone back. **Close task** gives the new finish the zone of the rule set, also when the start has a zone of
its own. A new [rule set](#rules) removes the own zones of all points.

Only the start and the finish can have a line. The core rejects an edit that gives a turnpoint a line.

The zone has the values of an `ObsZone` line in a
[SeeYou CUP file](https://github.com/naviter/seeyou_file_formats/blob/main/CUP_file_format.md). The zones of
the rule sets use the same values. They describe a center line through the point, an outer sector between R2
and R1, and an inner sector inside R2:

| Value | Meaning | Limits |
| --- | --- | --- |
| Style | Direction of the center line: symmetrical, to the next, previous, or start point, or fixed | |
| R1 | Outer radius, or half the length of a line | 100 m to 200 km, for a line 50 m to 50 km |
| A1 | Half the angle of the outer sector | 0.5° to 180° |
| R2 | Inner radius | 0 to 50 km, and smaller than R1 if the zone is not a line |
| A2 | Half the angle of the inner sector. With 0°, the area inside R2 does not belong to the zone. | 0° to 180° |
| A12 | Fixed direction of the center line from the zone to the point. The zone is on the opposite side. | 0° to less than 360° |
| Line | The zone is a line, which ignores A1, R2, and A2. Their limits also apply to a line. | |
| Distance to edge | The distances of the task end at the edge of the zone and not at its center. Only a finish with a cylinder uses this value. | |

A cylinder has an A1 of 180°. The 10 km Keyhole has an R1 of 10 km, an A1 of 45°, an R2 of
500 m, and an A2 of 180°. In contrast to a CUP file, R1 can be empty. The sector then has no outer limit, as
in the DMSt and FAI rules. A line and a full circle always need an R1. The description of the CUP file does not
have "Distance to edge", but contest files contain it as `Reduce`.

The directions of the legs apply at the point itself, as in the rules. SeeYou uses the direction at the start
of each leg, so its center line can differ by more than 1° for a long leg. A style without another place,
such as "to the start point" for the start, uses the legs like the symmetrical style.

A zone with a missing value or with a value outside of its limits is invalid. Updraft does not use a part of
it, because a sector without its radius would have no limit. A line at a turnpoint is also invalid.

## Task editor

The task editor is a sheet above the map at `/task`. It opens with **Edit task** in the
[task panel](#task-panel), from the Navigation page, and from the warning about a failed save. The row "Task" of the
Main Menu and a task pin also open it while the task has fewer than two points.

The sheet has the same [heights](map-inspector.md#sheet-heights) as the map inspector. It opens at half,
or at the lowest height when it opens in the [add mode](#add-mode). In landscape, the sheet is a panel on
the left.

The editor hides the infoboxes, the target bar, the pinned targets, the map controls, and the
[distance circles](flight-view.md#distance-circles) of the Flight View. It also hides the bar of a
[replay](replay.md), which plays on. The flight data on the map stays visible, such as the ownship,
traffic, airspaces, and warnings. A tap on the map does not open the map
inspector.

### List of tasks

**Tasks** at the left of the header opens a page of the sheet with all tasks. An empty task has this button in the
action bar instead, and only when there is another task or the [task at takeoff](#task-at-takeoff). A
[replay](replay.md) does not have it, because it has only a copy of the open task. At full height in portrait, the
button has only its icon while undo and redo are next to it, because the distance range of an AAT would not fit in
one line otherwise.

The page opens at full height. The open task is the first row, and the others follow with the last edited one
first. After a change in flight, the [task at takeoff](#task-at-takeoff) is above them. An empty task has no row. A row has these parts:

- a small drawing of the route with north at the top and a larger dot for the start
- the [name](#name-of-a-task) of the task, if it has one
- the [distance](#distances) and the [shape](#shape), for example "480 km · Triangle". A task with one point has
  the name of this point instead.
- the mark "Active" for the open task
- the [rules](#rules), and the local day of the last edit for the other tasks, for example "Racing · DMSt ·
  Yesterday". The day does not change when the pilot only opens, names, or flies a task.
- the names of the turnpoints in one line, or of the start and the finish without a turnpoint. The start and the
  finish are not enough to tell two tasks apart, because most tasks start and finish at the same airfield.
- a button "⋮" that opens the [page of the task](#name-of-a-task)

A tap on a row opens the task at once and without a question, also in flight:

- The open task changes only after the core has all earlier changes of the pilot. Until then, the list stays,
  and taps have no effect.
- The page closes. The map shows the complete task. The sheet has its earlier height again.
- The [add mode](#add-mode) starts for a task with fewer than two points and ends for all others.
- The [undo steps](#undo-and-redo) end.
- The [progress](#progress) comes from the complete flight recording. When the pilot opens a task for the first
  time in this flight, its start is the next point. After the editor closes, the map asks about the last
  [start](#start). When the pilot accepts it, the points that the glider already reached count. A task that was
  open before in this flight continues with its own [selections](#selections) and accepted start.
- Without another navigation target, Updraft navigates to the task. A goto stays, so that the pilot can look at
  another task without losing it. [**Fly here**](#points) then starts the task navigation.
- An empty task is lost when another task opens, together with its name and its rules.

A tap on the open task only closes the page. The back button and the system Back do the same. The list has no
limit for the number of tasks.

### Name of a task

The button "⋮" in a row of the [list](#list-of-tasks) opens the page of this task. The task does not open. The page
has a field for the name and shows the same data as the row. The name can have up to 50 characters. Enter, a tap
on another place, and the system Back save it. An empty text removes the name. Different tasks can have the same
name.

The header of the editor shows the name before the [shape](#shape), for example "Task A · Triangle". A long name
gets an ellipsis, so that the lowest height of the sheet does not depend on it. At full height in portrait,
only the shape shows while undo and redo are in the header. The name of the task shows only in the editor. The
target bar, the Navigation page, and a pin show the word "Task".

The name has no [undo step](#undo-and-redo). An empty task has no row in the list, so the pilot can name a task
only from its first point on. A [replay](replay.md) does not show the name, because the pilot sees only a copy of
the task there.

### Copy of a task

**Copy** on the [page of a task](#name-of-a-task) opens a copy of this task at once. The copy has the same points,
[zones](#zones), [rules](#rules), [selections](#selections), accepted [starts](#start), and
[manual targets](#manual-targets), and the original stays in the list. The copy opens like [another task from the list](#list-of-tasks): the undo steps end, and a goto stays. The next point is
the same as in the original.

- **Name:** the copy has the name with the lowest number from 2 on that no other task has. A copy of "Task A" is
  "Task A (2)", and a copy of "Task A (2)" is "Task A (3)". The number can make the name longer than 50
  characters. The copy of a task without a name has no name.
- **Day:** the time of the copy is the time of its last edit. When the pilot opens another task, the copy is thus
  the first one of the others.

A [replay](replay.md) and an empty task have no copy.

### Removal of a task

**Remove** on the [page of a task](#name-of-a-task) removes the task without a question and returns to the
[list](#list-of-tasks). In the list, a row with the name and the button **Undo** takes the place of the task. Without
a name, it has the distance and the shape. Each removed task has its own row, so that the pilot can bring back the
tasks in any order.

- **Undo** brings the task back to the list with its name and its last edit. It does not open the task again, also
  when it was the open one.
- The rows with **Undo** stay while the pilot opens the page of another task. They end when the pilot leaves the
  list, for example to the points or to another task. The task is then lost.
- After the removal of the open task, an empty task is open, as after [**New task**](#new-task). Updraft then flies
  without a task. This stops the task navigation, but a goto stays. The [undo steps](#undo-and-redo) end.
- The removal of another task does not change the open one, its undo steps, or the navigation.

While the list or the page of a task is open, the map does not show **Undo** and **Redo**, because the pilot could
take them for the undo of a removal. A second tap at the place of **Remove** or **Undo** has no effect for 600 ms. It
would open the task below the finger. A [replay](replay.md) has no removal.

### Task at takeoff

After a change in flight, the pilot can bring back the task that was open at the takeoff. The first row of the
[list](#list-of-tasks) then has the heading "Task at takeoff" and shows this task. The row has a tinted background and
no "⋮".

The row shows while the glider is in the air and the open task has other points, [zones](#zones), or
[rules](#rules) than at the takeoff. This also applies when another task or an empty one is open. A new name and
other limits for the start and the finish do not count.

A tap on the row opens a [copy](#copy-of-a-task) of this task, for example "Task A (2)". A copy loses nothing: the
task from before the tap stays in the list with its changes. The row then disappears, because the open task has the
same content again. It shows again after the next change. The copy has only the [selections](#selections) and the
accepted starts from before the takeoff.

Without a task at the takeoff, there is no such row. The [storage](#storage) section tells which moment counts and
when Updraft removes the task. A [replay](replay.md) has no list and thus no such row.

### New task

**New task** opens an empty task with the [rules](#rules) of the open one, but without a name and without the limits
for the start and the finish, because each contest day can have others. It has no question, because the earlier task
stays in the [list](#list-of-tasks). The button is below the points and at the bottom of the list. In a [replay](replay.md), there is no such button.

While the empty task is open, Updraft flies without a task. This stops the task navigation, but a goto stays. The
[add mode](#add-mode) starts, and the task gets its place in the list with its first point.

### Add mode

In the add mode, each tap on a waypoint on the map adds it to the task without a question. A task with
fewer than two points opens in this mode, and the mode starts when a task loses its last point. **Add
points** in the action bar starts it, and **Done** ends it. An empty task is always in the add mode, so
it has neither button.

- **Waypoint:** a tap adds the nearest waypoint within the [radius](map-inspector.md#sources-of-the-results)
  of the map inspector. It counts only waypoints that the map shows, so it counts none below zoom 6. The
  new point goes to the end, or before the finish of a closed task.
- **Start:** a tap on the circle of the start closes a task with at least two points and ends the mode. In a
  closed task, it only ends the mode.
- **Last point:** a tap on its circle ends the mode, also when the start shares this circle. In a closed
  task, the last turnpoint counts as the last point. The second tap of a double tap on a waypoint does
  not count, so it does not end the mode.
- **Another point:** a tap on its circle adds its place again. A task can thus use a turnpoint twice.

A tap also counts for a circle up to 24 px from its middle, unless a waypoint is nearer.

A hint on the map tells what the next tap does, for example "Tap the next point, or tap S to close". A
tap beside all waypoints changes nothing, and "No waypoint here" shows for 3 seconds. Below zoom 6, the
message is "Zoom in to see waypoints". When Updraft has no waypoints, or is still loading them, the
message tells this instead. After a failed load, the sheet shows an error with a retry. A tap then opens
the lowest sheet at half, so that the pilot sees this error.

The mode sets the sheet to its lowest height, so that the map has more space. At its end, the sheet has
its earlier height again, unless the pilot changed the height in the mode. The lowest height hides the
errors of the sheet, so it opens at half when a change is rejected or not saved. The camera does not move
between two taps, and a double tap does not zoom the map. A tap that adds a point also closes the details
of another point.

**Close task** also ends the mode, and so does a [drag](#drag-on-the-map) that closes the task. While the
editor stays open, the undo of a close that ended the mode starts it again, so that the pilot can continue
after a tap on the start by mistake. The redo ends it.

In a task with at least two points, the system Back ends the mode, and the next Back closes the editor.
With fewer points, Back closes the editor at once. This loses no point, because each tap already changed
the task. Open details or an open search close first.

### Rules

The list starts with a row for the rules, also in an empty task. It shows the type and the default zones, for
example "Racing · DMSt", or the minimum time of an AAT, for example "AAT · 3:00 h". A tap on the row opens a
page of the sheet. The page opens at half height, so that the map shows the new [zones](#zones) at once. It has
these parts:

- **Type** is Racing or AAT. A change to Racing selects the zones of DAeC SWO.
- **Default Zones** are the zones of a racing task: DAeC SWO, DMSt, FAI, or Grand Prix.
- **Minimum time** is only for an AAT. It gives the [time left and the required speed](#task-panel) in the task panel.
  It is 3 hours at first. The buttons go to the next multiple of 15 minutes. The pilot can also type each time from
  0:15 to 12:00 hours. One or two typed digits are hours, and more digits also have the minutes, so "230" is 2:30. An
  invalid time shows an error, and Updraft does not save it.
- **Max. start height** and **Max. start speed** are the highest altitude above MSL and the highest ground speed that
  the contest permits at the start. They use the units of the [settings](settings.md) and are empty at first, which means
  that there is no limit. The pilot can type a height from 0 to 5000 m and a speed from 0 to 360 km/h. Updraft rejects
  other values with an error.
- **Min. finish height** is the lowest altitude above MSL that the contest wants at the finish. It uses the altitude unit
  of the [settings](settings.md) and is empty at first, which means that there is none. The pilot can type a height
  from 0 to 5000 m. An invalid height shows an error, and Updraft does not save it. The value changes the
  [arrival height](#arrival-height) in the task panel. A lower glider still reaches the finish, but Updraft
  [shows a warning](#height-at-the-finish).

The page opens at full height when the pilot taps a text field, so that the on-screen keyboard does not cover it.

A selection applies at once, and the page stays open. A new rule set gives all points its zones, also the points
with a [zone of their own](#zone-of-a-point). The limits for the start and the finish stay. The minimum time stays when the
pilot selects Racing and then AAT again. In flight, the rule set gives the zones, and it tells whether a reached
point [stays the next one](#navigation-target). A change of the minimum time has effect at once, also in flight. The IGC
file does not contain the rules.

While the page is open, the legs have no dots, and a drag on the map moves no point. The back button, the
system Back, and a tap on the map close the page. The tap also has its normal effect, for example a new point
in the [add mode](#add-mode).

### Points

The list has one row for each point, with the leg to this point above it. The row shows the name and the
[zone](#zones). A circle shows the role: S for the start, the number of a turnpoint or area, and F for the finish. The
mark "Next" shows the navigation target of the task, also while the primary navigation target is another one.

The row of each reached point shows the time at which the glider reached it, and the row of the start the time at
which the task started. A skipped point shows "Not reached", and a skipped start shows "No start". A point is skipped
when it has no time and comes before the next point or before a reached one. After the finish, this is each point
without a time. The next point itself is never skipped.

While the pilot flies to the start again, the times of the earlier attempt stay, until the pilot
[accepts](#start) the next start. "Not reached" then shows only before the last reached point. In an AAT, a
reached area shows its time also while it is still the next point.

During a drag and in a [preview](#preview-of-a-waypoint), a point keeps its text while it has the same role:
start, turnpoint, or finish. A new point has none.

A free point has the name "Free point" in the list, in the details, in the bar of a drag, and in a
preview. With the name, they show its distance and its true direction from the nearest waypoint of all
enabled files, for example "6.3 km · 190° from Altenkirchen". Without waypoints, and while they load, its
coordinates show instead.

In a task with at least two points, each row has a handle. A drag of the handle changes the order at
once, without a hold. The roles, the distances, and the route on the map follow the drag, and the drop
changes the task. A drop at the old place has no effect. Each point can go to each place, also when
the start and the finish are at the same place. A tap on the handle has no effect, and a drag on the
rest of the row scrolls the list or changes the height of the sheet.

The list scrolls while the finger is near its top or bottom edge, also at half height in portrait. If
the list is not at its top after a drop at half height, the sheet opens at full height. Otherwise, the
moved point could be hidden. A second finger, a rotation of the screen, a system gesture, or a change
to another app cancels the drag.

The action bar is visible at each height of the sheet. From the first point on, it has the button that
starts and ends the [add mode](#add-mode). In a task with at least two points, it also has the button
**Close task**, which adds the place of the start as the finish. In a closed task, this button is
**Closed**, and it removes the finish. The other points do not change. While the task has fewer than two
points, **Add by name** takes this place.

The other buttons are below the last point. In a task with at least two points, **Add by name** opens the
[search](#search) for a new point, and **Reverse** reverses the order of the points. From the first point
on, **New task** opens a [new empty task](#new-task).

A tap on a row opens the details of the point in the sheet, at the same height. A tap on the
[circle](#labels-on-the-map) of a point on the map also opens them, and at the lowest height, the sheet
then opens at half. In the [add mode](#add-mode), a tap on a circle has other effects. When points share
a circle, the next tap opens the details of the next point. A tap beside the circles closes the details,
and a tap on a waypoint also shows its [preview](#preview-of-a-waypoint). A tap on the map also closes the
search. The details have these buttons:

- **Fly here** makes the task the primary navigation target again, for example after a goto. It keeps the
  editor open. It is disabled while Updraft flies to this point, and in a task with one point. Updraft
  remembers a [selection](#selections) of another point than the next one.
- **Replace** opens the [search](#search) and gives the point another waypoint. The point keeps its place
  in the order, and it stays the navigation target if the pilot selected it.
- **Zone** opens the [zone page](#zone-page) of the point.
- **Remove** removes the point without a question and returns to the list.
- Two buttons move the point earlier or later in the task.

These buttons ignore taps for 600 ms after the details open, so that a double tap on a row does not
change the task. When a tap on another button closes the details, for example **Remove**, a second tap at
the same place has no effect for 600 ms. It would otherwise hit the list. This also applies to **Close
task**, because the second tap would open the task again, and to the buttons and the taps that start or
end the [add mode](#add-mode). A tap at another place ends this time, so that no fast tap is lost.
The time of the tap counts, also when a slow phone handles the tap later.

The back button and the system Back return to the list, which keeps its scroll position. The close
button closes the editor.

### Zone page

**Zone** in the details of a [point](#points) opens a page of the sheet that changes the [zone](#zones) of this
point. The page opens at half height, so that the map shows each change at once. It has a button for each type
of a zone and the values of this type:

| Type | Values |
| --- | --- |
| Cylinder | Radius. The finish also has [**Distance to**](#distances). |
| Line | Complete length. The page also shows the length to each side. A line is only for the start and the finish. |
| Keyhole | Outer limit (yes or no), radius, and radius of the inner cylinder |
| Sector | Radius, angle, and direction. It is only for an area of an AAT. |
| Custom | Outer limit, outer radius, outer angle, inner radius, inner angle, and direction |

- **Keyhole** always has a sector of 90°, and the legs give its direction, as in the contest rules.
- **Custom** can be each valid zone. For example, an inner angle of 0° gives a sector with a minimum distance
  from the point. The inner angle shows only when the inner radius is not 0.
- **Area of an AAT:** a turnpoint of an AAT has the types Cylinder, Sector, and Custom. It has no choice of the
  outer limit, because an area always has one. The start and the finish of an AAT have the same types as in a
  racing task.

The page finds the type from the values, because a zone stores no type. A custom zone with the values of a
keyhole is thus a keyhole when the page opens again. While the page is open, Custom stays selected.

A new type starts with the zone of the rules, if they give this type to the point. For example, a line at the
start of a DAeC SWO task has 20 km. Otherwise, a cylinder starts with 500 m, a line with 1 km, and a keyhole with
the 10 km Keyhole. In an area, a cylinder and a sector keep the radius, or start with 20 km. A sector starts with
90° from the legs. Custom keeps the values of the zone. After a line, it starts with the 10 km Keyhole.

**Direction** is "Legs" or "Fixed". A fixed direction is the true bearing from the point to the middle of the zone.
It starts with the direction that the zone has, in full degrees. For a sector between two bearings of a task sheet,
the pilot enters the angle between them and the bearing in their middle.

**Distance to** is "Edge" or "Center". It tells where the [distances](#distances) of the task end, and shows only for a
finish that is a cylinder. "Custom" can be such a cylinder too. The type Cylinder starts with the value of the
[rules](#rules) when they give the finish a cylinder, and otherwise with "Center". A new radius does not change it.

The buttons next to a value go to the next usual value, for example from 5 km to 10 km. The buttons for the bearing
go to the next multiple of 10°. The pilot can also type each value within these limits:

- **Radius:** 0.1 to 200 km, and larger than the inner radius
- **Length:** 0.1 to 100 km
- **Inner radius:** 0 to 50 km, and for the inner cylinder of a keyhole at least 0.1 km
- **Inner angle:** 0° to 360°
- **Angle and outer angle:** 1° to 360°. A sector and a zone without an outer limit have at most 359°, because a
  full circle without a limit would be the whole Earth. For this reason, a full circle becomes a sector of 90°
  when the pilot removes the limit.

The fields are always in km, also for 500 m. An invalid value shows an error, and Updraft does not save it. The page
opens at full height when the pilot taps a field, so that the on-screen keyboard does not cover it.

Each tap on a button and each typed value is a step for [undo and redo](#undo-and-redo). **Use zone of the rules**
brings back the zone of the [rule set](#rules). It shows only while the zone differs from it. Neither the list nor
the details mark a zone that differs from the rules.

**Map:** the map moves to the point and its zone when the page opens. It moves again only when the zone does not fit
or is very small, so that the pilot sees each change of the size. After the page closes, the map shows the complete
task. When the pilot moves the map while the page is open, it stays there.

The legs have no dots while the page is open, and a drag on the map moves no point. The back button and the system
Back return to the details. A tap on the map closes the page and also has its normal effect.

### Labels on the map

While the editor is open, the map shows these labels of the task. The Flight View does not have them.

- **Circle:** each point has a circle with its role, as in the list. Points share one circle when their
  circles would hide each other, for example "S/F" for the start and the finish of a closed task. The map
  zoom decides this, so near points get their own circles when the pilot zooms in.
- **Name:** the name of the waypoint is next to the circle. A [free point](#points) has only the circle.
- **Leg:** the length of each leg and its part of the total distance are in the middle of the leg, for
  example "185 km · 39 %". The sheet can hide the list, and the map then still shows these values.
- **Dot:** a dot in the middle of the leg [inserts a point](#insert-on-the-map).

A name and a leg text do not show when they have no space beside other labels. The labels are above all
other parts of the map, also above the ownship. On the ground, the glider is often at the start, and its
symbol would hide the circle.

The map does not show its own label of a waypoint in the task, because the name would show twice. The
arrival height of this waypoint thus also does not show in the editor.

### Drag on the map

A drag of a [circle](#labels-on-the-map) on the map moves its point to another waypoint, or makes it a free
point. A tap never makes a free point. The drag also works in
the [add mode](#add-mode). A drag starts after a way of 8 px, so a short tap stays a tap. The finger can
also be beside the circle, within 24 px of its middle. No drag starts while the search is open, or at
full height in portrait.

- **Place:** the point rises to 56 px above the finger, so that the finger does not hide it. It has a ring.
  It snaps to the nearest waypoint within 24 px that the map shows at its zoom, or to the place of another
  task point, which can be a free point. The old place of the point also attracts it when this is a
  waypoint, so that the pilot can bring it back. It leaves such a place after 32 px, or when another one is
  nearer by 8 px. The route, the list, and all distances follow it.
- **Free point:** beside all waypoints, the point follows the finger, and a drop there makes a free point.
  This also applies while the map shows no waypoints: below zoom 6, while they load, and after a failed load.
- **Short way:** a drop beside all waypoints puts the point back when the finger never was 40 px from its
  start. The way of the map at an edge also counts. A tap that slips thus makes no free point. For a small correction of a free point, the pilot moves
  the finger away and back.
- **Shared circle:** when points share a circle, the drag moves the point with open details. Otherwise, it
  moves the last point of the circle. Only one point moves. A drag of the circle "S/F" of a closed task
  thus moves the finish and opens the task.
- **Closing:** a dragged start or finish snaps to the other one within 16 px, also when another waypoint is
  nearer. A drag can thus close a task with at least three points.
- **Neighbors:** two points that follow each other must not be at the same place. The point thus does not
  snap to the place of the point before or after it.

A bar shows the role and the name of the point, the legs beside it, the [shape](#shape), and the total
distance or the [distance range of an AAT](#distances). It does not follow the point, so that the pilot can
read it. It is at the top of the map area that the sheet does not cover, and at the bottom only while the point
is near the top. At the place of the point before or after it, the bar tells this instead of the name. The
buttons, the hint, and the messages on the map are hidden during the drag, because they could cover the point.

The map moves while the finger is near an edge of its free area. At the top, the point counts and not the
finger.

The drop changes the task. During the drag, Updraft sends nothing to the core, because each change derives
the [progress](#progress) again. When a drop puts the point back, a message shows the reason. A drop at the
old place has no effect. When the drop changes another point than the one with open details, the details close.

A second finger, a rotation of the screen, a system gesture, the system Back, or a change to another app
cancels the drag. After a second finger, both fingers move and zoom the map at once.

### Insert on the map

Outside of the [add mode](#add-mode), each leg has a white dot in its middle. A drag of the dot inserts a
point into this leg. It works as the [drag of a circle](#drag-on-the-map). A tap on the dot inserts the
nearest waypoint within 24 px of the dot. When there is none, a message tells the pilot to drag the dot. A
second tap at the same place has no effect for 600 ms, because it would hit the new point. A tap beside a
dot or a circle counts only when no waypoint is nearer. Otherwise, it shows the
[preview](#preview-of-a-waypoint) of the waypoint.

A dot does not show less than 32 px from the middle of a circle, because it would touch the circle. The
pilot can zoom in to see it. When two dots are less than 20 px apart, only the dot of the later leg shows.
In an out-and-return task, a new point thus goes on the way back. The dots are hidden during a drag,
during a preview, and while the search is open.

An insertion closes the details of another point and does not open those of the new one, so that the sheet
does not cover the map after each step.

### Preview of a waypoint

Outside of the [add mode](#add-mode), a tap on a waypoint on the map shows a preview: the waypoint is a new
point in the leg with the smallest detour. The detour is the distance by which the new point makes the task
longer. The tap finds the nearest waypoint within 24 px, as in the add mode. Updraft sends nothing to the
core before the pilot inserts the point.

The new point has a ring on the map. Its two legs are dashed, and the leg that they replace is dotted. The
sheet goes to its lowest height and shows the name, the points before and after the new one, the detour,
and the new total distance. For an AAT, it shows the new [distance range](#distances) instead of the detour
and the total distance, because both go through the centers of the areas. At a larger height and in landscape,
it also shows the list with the new point. The order of this list is fixed, so its rows have no handles. The
sheet has these buttons:

- **Other leg** shows the point in the leg with the next larger detour. After the leg with the largest one,
  it starts again. It leaves out a leg that starts or ends at the place of the waypoint, because two points
  that follow each other must not be at the same place. Without another leg, it is disabled.
- **Insert** changes the task and returns to the list.
- **Cancel**, the ✕ in the header, returns to the list without a change. **Undo** and the system Back do the
  same.

A drag of the new point moves it to another waypoint or makes it a free point. It works as the
[drag of a circle](#drag-on-the-map), but the drop changes only the preview. The point stays in its leg,
also when another leg has a smaller detour for the new place. After a canceled drag, the point has its
place from before the drag. The drag of another circle ends the preview
and moves that task point.

A hint on the map tells that the pilot can drag the point. It is hidden while it would cover the point.

When two detours are equal, the later leg comes first. In an out-and-return task, the point thus goes on
the way back. The preview is always between two points. For a new finish, the pilot uses **Add points**.

A tap on another waypoint shows the preview of this one, again in the leg with its smallest detour. A tap
on the circle of a task point, or on its row in the list, ends the preview and opens the details of this
point. A tap on the new point has no effect, and a tap beside everything ends the preview. **Redo** also
ends the preview and makes the last undone change again.

After the preview, the sheet has its earlier height again, unless the pilot changed the height. A second
tap at the same place has no effect for 600 ms after the preview starts or ends, and a double tap does not
zoom the map.

A task with one point has no leg. A tap on a waypoint outside of the add mode then adds it as the finish.

### Search

The search is a page of the sheet that finds the waypoints of all enabled files by name. It opens at full
height, and the on-screen keyboard opens with it. After **Add by name**, a tap on a waypoint adds it at
the end of the task. In a closed task, the new point goes before the finish, so the task stays closed.
After **Replace**, it gives the waypoint to the point of the details. When this point is the start or the
finish, the other one does not change. The page then closes, and the sheet has its earlier height again.

The nearest waypoints come first, also without a text. The page shows up to 50 waypoints with their
distance and their true direction. Both start at the last point, at the last turnpoint of a closed task,
or at the point that the pilot replaces. In a task without points, they start at the position of the
glider when the page opened. The list thus does not move below the finger. Without a position, the
waypoints are in alphabetical order without distances.

The search finds all words of the text in any order, and a word can be a part of the name. It ignores
case and accents. An umlaut also matches both spellings without one: "Merzbrück" finds "Merzbrueck" and
"Merzbruck", and both of them find "Merzbrück".

The search does not put two points that follow each other at the same place. The page shows a waypoint at
the place of the last point in grey with the reason, and a tap on it has no effect. In a closed task,
this applies to the last turnpoint and to the finish. For **Replace**, it applies to the point itself and
to the points before and after it. Without these rows, a search for their names would look like missing
data.

The page tells when no waypoint has the name, when Updraft has no waypoints, and while it loads them. When
Updraft cannot load them, the page shows an error with a retry.

At full height in portrait, the page has no buttons for undo and redo, because it covers the list and the
map, and the pilot could not see the result. At a lower height and in landscape, the buttons are on the
map.

The back button and the system Back return to the list or to the details. The close button closes the
editor. When the task no longer has the point to replace, for example after an undo in landscape, the page
closes and the list shows. When a tap opens or closes the page, a second tap at the same place has no
effect for 600 ms.

### Undo and redo

The pilot can undo and redo each change of the points: an added, inserted, replaced, moved, or removed point, a new
order, **Reverse**, **Close task**, and the removal of the finish with **Closed**. The steps also include each change
of a [zone](#zone-page), of the [rule set](#rules), of the minimum time, and of a limit for the start or the finish. A
complete drag is one step. A canceled drag and a drop at the old place are no steps. A new change removes the steps that the
pilot can redo. **Fly here** does not change the points, so it has no step. A new [name](#name-of-a-task) has no step
either.

The buttons **Undo** and **Redo** are on the map, at the right above the sheet. They show from the first
change on. A button without a step is then disabled and keeps its place, so that a fast tap cannot hit
the other button or the map. During a [preview](#preview-of-a-waypoint), **Undo** ends the preview and does
not take back a change. The buttons thus also show in a preview before the first change. At full height in
portrait, the preview has neither button. A preview is no step.

The buttons do not show on the map while the [list of tasks](#removal-of-a-task) is open.

The lowest height of the sheet does not depend on the number of points, so an undo or a redo moves the
buttons only when it ends a preview, or when it starts or ends the [add mode](#add-mode).

At full height in portrait, the sheet covers the map, and the buttons are in the header of the list and of
the page for the [rules](#rules). In the details of a point, they are below the order, and on the
[zone page](#zone-page), they are at the bottom of the sheet, because the header has no space for them next to a
long name. The details close when an undo removes their point.

A short message on the map names each change, each undo, and each redo for 3 seconds, for example
"Undone: Point removed". In the [add mode](#add-mode), a new point has no message, because the hint shows
at the same place. At full height in portrait, there is no message. The message of a point from the
[search](#search) shows when the page closes and the map is visible again.

The steps stay when the editor closes. They are lost when another task opens, when the pilot removes the
open task, and when Updraft restarts, and also when Android loads the page again while Updraft runs, for
example after a change of the system font size. After a rejected change, the steps are those from after the
last change that the core accepted. A failed save keeps all steps.

An undo brings back the rules and the points with their [zones](#zone-of-a-point). The core then derives the
[progress](#progress) and the [next point](#navigation-target) again. An undo of the removal of a point also
brings the [selection](#selections) of this point back.

### Distances

The header shows the total distance of a task with at least two points. Each leg shows its length, its
part of the total distance, and the true direction at its start, for example "185 km · 39 % · 087°".
The total is the sum of the legs between the centers of the points. It is not a scored distance.

The last leg ends at the center of the finish, or at the edge of its cylinder with **Distance to** "Edge" on the
[zone page](#zone-page). The last leg and the total are then shorter by the radius of the cylinder. A leg that
starts inside of the cylinder has a length of 0. The list and the map show only the shorter length. The route on
the map still goes to the center, as the guidance does.

For an AAT, the header shows the distance range instead, for example "331–411 km". These are the lengths of the
shortest and of the longest route. Each route starts at the center of the start, goes through one place of each
area, and ends at the same place as the last leg: at the center or at the edge of the finish.

- The range is not a scored distance.
- A place inside of an area counts too. When the start and the finish are inside of the only area, the shortest
  distance is thus the direct way between them.
- An AAT shows only one distance when both ends of the range have the same text, for example without an area.
- An area without an outer limit counts only with its center. The [zone page](#zone-page) prevents such an area,
  but a stored task can have one.

The legs of an AAT still go through the centers of the areas. Their parts refer to the total of these legs,
which the header does not show.

The editor calculates these values itself, so that each edit shows at once. It uses the WGS84
ellipsoid, as the core does. The distances use the selected [unit](settings.md#display-units) and the
number format of the language. A distance of 10 or more in this unit has no decimal.

### Shape

From the second point on, the header shows the shape of the task below the total distance, instead of the
title "Task" and behind the [name](#name-of-a-task). Updraft finds the shape from the points, and the pilot does not select it. In a replay, the
title stays, for example "Replay task · Triangle". The bar of a [drag](#drag-on-the-map) also shows the shape,
so that the pilot sees each change of it.

| Shape | Task |
| --- | --- |
| Goal flight | Only a start and a finish |
| Out and return | Closed, with one turnpoint |
| Triangle, DMSt triangle, or FAI triangle | Closed, with two turnpoints. Some tasks with three turnpoints are also triangles. |
| Quadrilateral | Closed, with three turnpoints. The route turns to the same side at the start and at each turnpoint. |
| Number of turnpoints, for example "4 turnpoints" | All other tasks, such as a task with turnpoints that is not closed, or several laps |

The shape uses the legs between the centers of the points, also when the [distances](#distances) end at the edge of the
finish.

An AAT shows the number of its areas instead, for example "2 areas", because its rules know no shapes. Points at
the same place that follow each other count as one corner.

The name of a triangle tells which rule its legs meet. It does not depend on the [rule set](#rules) of the task:

- **FAI triangle:** the shortest leg has at least 28 % of the distance of the triangle. From 750 km, it is
  sufficient that the shortest leg has at least 25 % and the longest at most 45 %. This is the rule for records
  of the FAI Sporting Code. Each FAI triangle also meets the rule of the DMSt.
- **DMSt triangle:** the triangle has from 500 km to less than 750 km and meets only the rule with 25 % and
  45 %. The DMSt uses this rule from 500 km on.
- **Triangle:** the legs meet neither rule.

In a closed task with three turnpoints, the start can be beside a triangle, which the turnpoints then make alone.
Both rules use only the three legs between the turnpoints and do not limit the place of the start. The total
distance still has all legs. Updraft uses the first of these shapes that applies:

1. A triangle, when the start is on the leg from the last to the first turnpoint. The way through the start can
   be up to 3 % longer than this leg. For a leg of 150 km, the start can be 18 km beside its middle.
2. A quadrilateral.
3. An FAI triangle or a DMSt triangle between the turnpoints.
4. "3 turnpoints".

A quadrilateral has no corner that points inwards, and its route does not cross itself. A task with the zones of
the DMSt has one exception, because the rules of the DMSt define the quadrilateral as two triangles that share a
leg. The triangles must not cover each other, and both must meet the 28 % rule, or both the rule for triangles
from 500 km. One corner can then point inwards.

### Camera

The camera shows all points of the task in the map area that the sheet does not cover. The [zones](#zones) of
the outer points can go beyond this area:

- It moves when the editor opens, after each change of the route, and when this area changes. A new
  order of the points does not move it, because the points stay the same. At full height in portrait,
  the camera does not move, because the sheet leaves only a strip of the map. It moves when the sheet
  becomes lower again.
- In the [add mode](#add-mode), a tap on the map does not move it. After the first tap, it stays until
  the mode ends, until the pilot adds a point by name, or until the height of the sheet changes.
- A [preview](#preview-of-a-waypoint) does not move it, so that the next tap hits the place that the pilot
  sees. It moves when the preview ends, and when the pilot raises the sheet.
- During a [drag on the map](#drag-on-the-map), it does not move by itself. It moves after the drop. In
  the add mode and in a preview, it also stays after the drop.
- While the [zone page](#zone-page) is open, it shows the zone of the point instead of the complete task.
- After the pilot moves the map, the camera stays in place. A movement at an edge during a drag also
  counts. If the task has points, the button **Show the whole task** then shows on the map, at the left
  above the sheet, except while the zone page is open. It moves the camera to the task and turns the
  automatic movement on again.
- The smallest zoom is 4, as in the [Flight View](flight-view.md#map-session). An out-and-return task of
  1000 km thus fits on a phone.
- A task without points shows the ownship in the middle of the area, and a task with one point shows
  this point. The zoom is then the zoom from before the editor.
- The map has no tilt while the editor is open, and the camera does not follow the ownship.

When the editor closes, the map returns to its previous center, zoom, bearing, and pitch. Follow mode
turns on again if it was on before, also when the pilot moved the map in the editor.

### Close

From the Main Menu, the editor opens as a [control sheet](flight-view.md#control-sheets), so it closes to
the Flight View or to the map inspection. From the [task panel](#task-panel), it replaces the panel and closes in the
same way. From the Navigation page, the system Back returns to that page.
The close button then opens the Flight View. The history keeps no entry of a closed editor.

## Task panel

The task panel shows the pilot the next point and the values of the open task in flight. It is a
[control sheet](flight-view.md#control-sheets) at `/task-panel`. These ways open it:

- a tap on the target bar while the task is the primary navigation target
- the row "Task" of the Main Menu, also after the finish and during a goto
- a tap on a task pin

With fewer than two points, the Main Menu and the pin open the [task editor](#task-editor) instead. **Edit task** in the
panel also opens it.

In an AAT, the panel has the button **Move target**. It opens the
[details of the next area](map-inspector.md#area-details), or of the first area before the start. The details take the
place of the panel. The button shows only while an area is ahead and the task is the primary navigation target. During a
goto, the panel has the button [**Fly task**](#arrows) instead.

The header shows the role and the name of the [next point](#navigation-target), or "Task finished" after the finish. The
values depend on the phase of the task:

| Phase | Values |
| --- | --- |
| The next point is the start | Last start, present height and ground speed next to their limits, task distance, predicted finish |
| On the task | Remaining distance, arrival height, task speed, speed of the last 60 minutes, time since the start, predicted finish |
| After the finish, or while the glider already reached the finish and it is still the next point | Task speed, duration, start, finish, task distance |

An AAT shows other values before the finish:

| Phase of an AAT | Values |
| --- | --- |
| The next point is the start | Minimum time, task distance, required speed, last start, present height and ground speed next to their limits, predicted finish |
| On the task | Time left, remaining distance, required speed, task speed, speed of the last 60 minutes, arrival height, predicted finish |

- **Task distance** is the sum of the legs between the centers of the points, or the [targets](#targets) in the areas
  of an AAT. The last leg ends at the center of the
  finish, or at the edge of its cylinder, as [**Distance to**](#distances) tells. The distance does not contain the way
  to the start. In an AAT, a line below it shows the [distance range](#distances) of the task editor, for example
  "331–411". The line does not show when both ends have the same text. After the finish of an AAT, the distance goes
  through the [scored places](#scored-places) instead.
- **Remaining distance** is the way from the glider to the center of the next point, and from there along the legs to the
  finish. In an AAT, it goes through the [targets](#targets) of the areas. It ends at the same place as the task distance. When this is the edge and the finish is the next
  point, the distance is 0 inside of the finish cylinder. It has the color of a stale value while the position of the
  glider is stale. Without a position, a dash shows.
- **Arrival height** is the height at the finish [after a glide along all remaining legs](#arrival-height). It is the
  height above the [minimum finish height](#rules). Without one, it is the height above the elevation of the finish and
  the [arrival reserve](settings.md). A negative value has a minus sign.
- **Last start** is the start that the next selection of another point [accepts](#start). The bar on the map does not show
  each of these starts, for example not after **Ignore** or for a start during the launch. While the pilot flies to the
  start again, it is the start of the earlier attempt until the glider starts again. Without a start, a dash shows.
- **Height and ground speed** show only with a [limit for the start](#rules), which is below the value, for example
  "max. 1500 m". The limit has the caution color while the value is above it. The height is the MSL altitude that Updraft
  shows. A stale value has the color of a stale value. Without an altitude or a ground speed, a dash shows above the
  limit. The ground speed is the present one, but the [speed at the start](#limits-of-the-start) is an average.
- **Task speed** is the [covered distance](#task-speed) divided by the time since the start. After the finish, it is the
  task distance divided by the duration. When an AAT is shorter than the minimum time, it is the task distance divided by
  the minimum time, as in the contest rules.
- **Speed of the last 60 minutes** is the way that the glider [covered](#speed-of-the-last-60-minutes) in this time,
  divided by 60 minutes. In the first 60 minutes after the start, a dash shows.
- **Time since the start** is in hours and minutes. It ends at the last recorded fix, so it stops while the position is stale.
  Without a start, it shows "No start", and the speeds are a dash.
- **Time left** is the [minimum time](#rules) of an AAT minus the time since the start, in hours and minutes. When the
  minimum time is over, the value has the name "Minimum time" and counts up, for example "+0:12". The time left rounds
  up to full minutes, and the time after it rounds down, so "+0:00" follows "0:01". It stops while the position is
  stale. Without a start, it shows "No start".
- **Required speed** is the speed that the pilot needs to end an AAT exactly after the minimum time. It is the remaining
  distance divided by the time left. Before the start, it is the task distance divided by the minimum time. A dash shows
  when the minimum time is over, when the value has more than three digits, and on the task without a start. Before the
  start, a line below it shows the speeds for both ends of the distance range. This line does not show when both ends have
  the same text, or when an end has more than three digits.
- **Predicted finish** is the local time at which the glider [probably finishes](#predicted-finish) the task, in hours and
  minutes. The value has the name "Finish", as the real time after the finish, which also has seconds. In an AAT, a line
  below it shows the difference from the [minimum time](#rules), for example "+0:08". It has a plus sign after the minimum
  time and a minus sign before it. It drops the seconds, so a difference of less than a minute is "+0:00". The line has no
  caution color, because the prediction is not exact. On the task without a start, the line does not show.
- **Duration** is the time from the start to the finish, in hours, minutes, and seconds. In an AAT, a warning below it
  tells by how much the flight was shorter than the minimum time, for example "0:06 too early". It rounds up to full
  minutes. The finish still counts.
- **Start** is the time at which the task started, or "No start" when the pilot skipped the start.

After the finish, the [skipped](#points) turnpoints and areas show above the values, for example "Not reached:
2 · Trier". A skipped start shows only as "No start". A warning below the time of the finish tells when the glider was
[too low](#height-at-the-finish). In each phase, a warning also tells when the start was above
[its limits](#limits-of-the-start).

The speeds, the time since the start, the time left, and the predicted finish have the color of a stale value while the
position of the glider is stale. Without a position, they are a dash. The values after the finish and the required speed before the start need
no position.

Before the finish of an AAT, the distances, the required speed, the arrival height, and the predicted finish go through
the [targets](#targets) of the areas. The task speed and the speed of the last 60 minutes use the
[places that the glider reached in the areas](#covered-distance-of-an-aat) instead.

### Targets

Each area of an AAT has a target, which is the place where the pilot plans to turn. The target bar, the course line, and
the remaining values go to the target of the next area. A target is automatic until the pilot
[moves it](#manual-targets). These rules apply to an automatic target:

- **Before the area:** the target is where the pilot has to turn, so that the flight ends shortly after the minimum time.
  The [time plan](#time-plan) gives this place.
- **Beside the planned way:** the target of the next area is in front of the glider. It moves to the side of the glider
  along the places with the same task distance, so the way becomes shorter and the task distance does not. It does not
  move farther to the side than the glider is, and in total not more than two times this distance. Circles near the last
  turn thus do not swing the target across the area.
- **In the area:** as soon as the glider reaches a place that gives at least the task distance of the planned place, the
  target is at the reached place with the longest task distance. The target thus moves with the glider when the pilot flies
  deeper into the area. When the glider turns back there, the target stays at the best place, also when the plan has more
  time later.
- **A turn before the planned place:** while there is time for a farther place, the target goes on to this place. It goes
  back to the best place when the time is over. At this limit, a small change of the height or the wind can move the target
  from one place to the other, because Updraft does not remember earlier targets.
- **After the turn:** the target bar and the remaining values go back to the target until the
  [next point](#navigation-target) changes, because Updraft cannot know whether the pilot turned for good. A tap on the
  right [arrow](#arrows) shows the values for the way from the glider to the next area.

In an area almost on the direct way between the points before and after it, the best place can be near the entry. The
target is then behind the glider until the next point changes. After a selection of an earlier area, the later areas also
begin with a new target, although the glider already reached them.

An automatic target follows from the task, the flight, and the present conditions, so it is not stored.

These rules apply to each target:

- **Arrival height:** the target bar uses the terrain elevation at the target, and a dash shows without terrain data. A
  target at the center has the elevation of the task point.
- **No effect:** a target does not change the declaration in the IGC file, the [scored places](#scored-places), or the
  task speed.

### Manual targets

A manual target is at the place to which the pilot moved it. It never moves by itself, also when the glider flies deeper
into the area or past the target. The guidance and the remaining values then go back to it until the
[next point](#navigation-target) changes. The other targets stay automatic and [share](#time-plan) the changed time. When
no other area can balance the change, the flight ends earlier or later than planned.

- **How to move a target:** a [drag of its mark](map-inspector.md#drag-of-the-target) or a tap in the area moves it while
  the [details of the area](map-inspector.md#area-details) are open. The button **Move target** in the
  [task panel](#task-panel) opens the details of the next area. A switch there fixes the target at its present place, or
  makes it automatic again.
- **In the area:** the target cannot be outside of its area. A place outside gives the nearest place at the edge.
- **With the task:** a manual target is a part of the [stored task](#storage). It stays after a restart, in a
  [copy](#copy-of-a-task), on another day, and after **New flight**. A [replay](replay.md) begins with the present targets.
- **Change of the task:** when the target is outside of its area after a change, it is automatic. The same applies when the
  point is not an area any more. An undo brings the manual target back, and so does each later change after which the area
  contains it again.
- **No edit:** a moved target is not a change of the route. It has no [undo step](#undo-and-redo), and it changes neither
  the time of the last edit nor the progress.

### Time plan

The time plan of an AAT gives the [targets](#targets) from the next area on. The plan ends some minutes after the
[minimum time](#rules), because an early finish costs much more speed than a late one, and the prediction is not exact.
The pilot sets this time with the [time reserve](settings.md#glide-settings). The [predicted finish](#predicted-finish) of
each task uses the same prediction.

- **Range:** each automatic target is between the place of the shortest and the place of the longest route through its
  area. A [manual target](#manual-targets) is the only place of its area in the plan. All automatic
  targets are at the same part of the way between these places, so they share each change of the time. This includes the
  area in which the glider is. The shortest route begins at the glider, and in a reached area at the place of the entry.
  The longest route begins at the start, or at the best place in the area before. When the target is at a reached place,
  both routes through the later areas begin there.
- **Too little or too much time:** the targets are on the shortest or on the longest route.
- **Speed:** the prediction uses the MacCready theory with the polar of the active aircraft, the last known wind, and the
  MacCready setting. A higher setting gives a higher speed, and the targets are farther away. The pilot, or the
  [automatic mode](automatic-maccready.md), thus adjusts the plan with this setting. The real speed of the flight has no effect.
- **MacCready 0:** the theory has no climbs and gives no time. The targets are then on the shortest route. The
  same applies when the wind is too strong for the way.
- **Height:** the glider needs no climb for the present height above the [minimum finish height](#rules), or above the
  elevation of the finish and the [arrival reserve](settings.md). Below it, the glider must climb first. The height does
  not count on the ground or while the elevation of the finish is not known.
- **Before the start:** the plan is for a start now with the complete minimum time.

An automatic target begins at the center of the area without a polar, and on the task without a start or without a
position. This is also so in a sector, where the center is a corner. When the center is outside of the area, the target is
at the inner edge, in the middle direction of the area. The rule for a reached place still applies. In
an area without an outer limit, the automatic target is always at the center until the glider reaches a better place.

### Scored places

After the finish of an AAT, the task distance goes through one place in each area. Updraft selects the places that together
give the longest distance, in the order of the areas and of the flight. This is the rule of the FAI Sporting Code Section 3
Annex A, 6.3.2. The distance begins as the [covered distance](#task-speed), and it ends at the edge or at the center of
the finish, as [**Distance to**](#distances) tells.

- **Reached area:** a place is a recorded fix in the area between the start and the finish. A better place still counts
  after the pilot selected the next point. After a start, the time of a selection thus has no effect on the distance.
- **Area without a fix:** when only the track between two fixes goes through the area, the places where the track enters
  and leaves it count.
- **Skipped area:** the place at which the glider was closest to the area counts, or the best place in it when the glider
  was inside. The places in the reached areas do not depend on it. A scorer gives no distance after a missed area.
- **Position jump:** each fix after a confirmed [position jump](flight-data.md#position-jumps) counts as each other fix,
  but the track over the jump does not count. Wrong positions that last for some seconds can thus make the distance too
  long.
- **Without a start:** the distance begins at the center of the start. In the reached areas, the fixes count from the
  time of the first reached area on. For a skipped area before it, all earlier fixes of the flight count.

The places can change when the glider goes back to an area after the finish and finishes again.

### Route in flight

The Flight View shows the route of an AAT through one place in each area. The remaining values of the panel go through the
same places from the next point on:

- **Areas before the next point:** the scored place of the flight until now. The places follow the same rules as the
  [scored places](#scored-places) after the finish, but they give the longest way to the target of the next area. They can
  thus change until the finish. An area that is not reached has the place at which the glider was closest to it, or the best
  place in it.
- **Next area and later areas:** the [target](#targets), also in an area that the glider already reached before the pilot
  went back to an earlier one.
- **Start as the next point:** the route goes from the center of the start through the targets. An earlier attempt has no
  effect.
- **After the finish:** the route goes through all scored places.

The route begins where the task distance begins, and ends at the center of the finish. The map marks the target of each
area from the next one on:

- **Automatic target:** a dot in the color of the task. The marker of the navigation target takes the place of the dot in
  the next area. While the pilot flies to another target, the next area has the dot too.
- **[Manual target](#manual-targets):** a larger mark with a padlock. It has the color of the navigation target while
  Updraft guides to it, and the color of the task otherwise.

The [task editor](#task-editor) shows the route through the centers, because the pilot edits these places there. A racing
task has no route in flight.

### Line of equal distance

A dashed line in each area of an AAT shows all places that give the same task distance as the place of the
[route in flight](#route-in-flight) in this area. To make the task longer, the pilot crosses the line to its outer side. A
flight along the line gives no distance.

The line is a part of an ellipse. Its foci are the places of the route before and after the area, and in the last area the
center of the finish. The line ends at the edge of the area. When both sides of a narrow ellipse go through the area, the
area has two lines.

An area has no line in these cases:

- **Skipped area:** the pilot does not plan a turn there.
- **Place almost on the direct way:** the ellipse is then very narrow, and its lines would only be along the route. This
  applies when half of its width is less than 5 % of the outer radius of the area.
- **Place with the shortest or the longest distance:** the ellipse only touches the edge of the area there. The
  [time plan](#time-plan) gives such places with too little or too much time, and the shortest ones also with a MacCready
  setting of 0. The next area can still have a line then, because its shortest route begins at the glider and not at the
  place before the area.
- **Area without an outer limit:** it has no edge at which the line can end.

### Arrival height

The glide begins at the present altitude. It goes to the center of the next point, or in an AAT to the
[target](#targets) of the next area, and from there along the legs to the finish. The [minimum finish height](#rules) of the task tells where the glide ends and what the value counts from:

- **Without a minimum finish height:** the glide ends at the center of the finish, also when the [distances](#distances)
  end at the edge. The value is the height above the elevation of the finish and the [arrival reserve](settings.md). A
  positive value at the edge of a large cylinder could otherwise hide that the glider does not reach the airfield.
- **With a minimum finish height:** the glide ends where the distances end, which is the edge or the center. The value is
  the height above the minimum finish height at this place. The elevation of the finish and the arrival reserve do not
  count. In the finish cylinder, a last leg to the edge has a length of 0, so the value is the present altitude minus
  the minimum finish height.

The calculation is the same as for the [arrival margin](waypoints.md#arrival-margins) of a waypoint,
but each leg has its own headwind, tailwind, and crosswind from the direction of the leg. The air density is that of the
present altitude for all legs. Without a minimum finish height, the value on the last leg is thus the same as in the target
bar while the task is the primary navigation target. The target bar does not use the minimum finish height.

- **Terrain:** the calculation does not include the terrain and the height at a turnpoint. A positive value thus does not
  tell that the glider can reach each turnpoint.
- **Climbs:** the value assumes that the glider does not climb any more. A long way before the finish, it is thus some
  thousand meters below 0.
- **Automatic MC:** in the final glide, the [final glide MC](automatic-maccready.md#final-glide-mc) keeps the value near 0.
  MC then shows the spare height.

The value has the color of a stale value while the position or the altitude of the glider is stale. A dash shows without a
position, an altitude, or a polar. Without a minimum finish height, it also shows while the elevation of the finish is not
known. A [free point](#storage) without terrain data has no elevation. The same applies to a waypoint when
[its file has no elevation](waypoints.md#unknown-elevations). A dash also shows when the wind prevents the glide on a leg,
but this needs a wind of about 400 km/h.

### Predicted finish

Each task uses the prediction of the [time plan](#time-plan): the MacCready theory with the polar, the MacCready setting,
the last known wind, and the present height. The way is the remaining distance, so the flight ends at the center of the
finish or at the edge of its cylinder.

- **Before the start:** the prediction is for a start now. The way is the task distance, without the way to the start. On
  the ground, the present height does not count.
- **Difference in an AAT:** the automatic targets aim at the minimum time plus the
  [time reserve](settings.md#glide-settings). The difference is thus near the time reserve while the plan can balance the
  time.
- **Last area of an AAT:** the prediction contains the way to the target until the pilot selects the finish, as the other
  values for the rest of the task do.
- **First part of the flight:** until the first good climbs, the value is often much too late, because the
  [automatic mode](automatic-maccready.md) begins with a MacCready setting of 1.0 m/s. In recorded racing flights, the
  median error was about an hour 5 minutes after the start, 7 minutes with an hour left, and 1 minute with 10 minutes left.

While the position of the glider is stale, the value stays as it was at the last fix. A dash shows in these cases:

- There is no position, no altitude, or no polar, or the MacCready setting is 0.
- The elevation of the finish is not known, and the task has no [minimum finish height](#rules).
- The wind is too strong for a leg, or the finish is 24 hours or more away.
- The glider is on the ground and the start is not the next point, for example after an outlanding.

### Limits of the start

When the last start was above the maximum height or the maximum ground speed of the [rules](#rules), the start counts,
but Updraft shows each problem, for example "30 m too high" and "12 km/h too fast". The
[bar on the map](flight-view.md#detected-start) shows them, and the pilot can still accept the start. The panel shows the problems below the
last start, below the time since the start or the time left, or after the finish below the start.

- **Height at the start:** this is the MSL altitude that Updraft shows, interpolated between the two fixes around the
  start. As at the [finish](#height-at-the-finish), a scorer uses the pressure altitude of the logger. There is no warning
  when one of the two fixes has no altitude or a stale one.
- **Speed at the start:** this is the average ground speed along the track from 8 seconds before to 8 seconds after the
  start, as in the German contest rules (SWO 2026, 7.3.4). The warning thus appears about 8 seconds after the start. A turn
  in this time does not make the speed lower. There is no warning when the recording began less than 8 seconds before the
  start, or with a [position jump](flight-data.md#position-jumps) in this time.

The warnings use the present limits, so they change when the pilot corrects a limit after the start.

### Height at the finish

When the glider is below the [minimum finish height](#rules) at the finish, the finish counts, but Updraft shows a
warning, for example "30 m too low". The [message on the map](flight-view.md#reached-point) for the finish and the panel
after the finish show it. This also applies to an AAT.

The height at the finish is the MSL altitude that Updraft shows, interpolated between the two fixes around the finish. A
scorer uses the pressure altitude of the logger, which can differ by up to about 100 m on a warm or cold day. No warning
thus does not mean that the scorer accepts the height. There is also no warning when one of the two fixes has no altitude
or a stale one.

The warning in the panel uses the present minimum finish height, so it changes when the pilot corrects this value after the
finish.

### Task speed

The covered distance of a racing task is the way from the start over all points to the finish minus the remaining
distance, but not below 0. An AAT has [its own rule](#covered-distance-of-an-aat). The panel does not show the covered
distance. The start zone tells where the way begins:

- **Start line, and each start of a DMSt task:** at the center of the start. The contest rules measure from the
  center of a start line. The declared distance of the DMSt also counts from the center.
- **Each other start zone:** at the place where the glider left the zone. The FAI rules for a start cylinder also measure
  from the place of the start.

In a DMSt task, the way from the center to the edge of the start thus counts as covered at the moment of the start. The
speed is then too high for some minutes. In the first 5 minutes, a dash shows while the speed is above
[VNE](aircraft.md#speeds) of the active aircraft. Without a VNE, there is no such limit. There is also none after the 5
minutes, because a real speed over the ground can be above VNE in high wave with a tailwind.

With a skipped turnpoint, the covered distance still contains the legs to and from this point.

### Covered distance of an AAT

Before the finish, the covered distance of an AAT is the distance that the contest rules give for a flight that ends at
the present position. It has two parts:

- **The way to a place in a reached area,** through one place in each area before it. This part is 0 until the glider
  reaches the first area.
- **The covered part of the way to the next area.** This way ends at the place in the next area that is nearest to the
  glider. The covered part is its length minus the distance from the glider to this end, but not below 0. After the last
  area, the way ends at the center of the finish, also when the task distance ends at the edge.

Updraft uses the places that give the longest distance, as for the [scored places](#scored-places). This has some
effects:

- **At the entry into an area,** the distance has no step. While the glider has only places near the edge, a longer way
  that ends in the area before still counts.
- **A flight back** makes the distance shorter, but not shorter than the way to the best place in the reached areas.
- **A skipped area** counts at once with the place at which the glider was closest to it until now, or with the best
  place in it. The speed thus has no step when the glider reaches the area after it. A scorer gives no distance after a
  missed area.
- **Before a sector,** the distance can change by some kilometers in one step, because the nearest place can change from
  one side of the sector to another one.
- **The minimum time** has no effect on the task speed before the finish.

### Speed of the last 60 minutes

In a racing task, this speed compares the present distance to the finish with the distance 60 minutes before the last
recorded fix. The earlier distance goes from the place of the glider at that time over the points that the glider passed
since then to the next point, and along the legs to the finish:

- **A reached point** counts with its center.
- **A skipped point** counts with the place at which the glider was closest to it. The legs to and from its center thus
  do not count, unlike in the task speed. Otherwise, a skipped point would increase this speed too much for up to 60
  minutes. Several skipped points in a row count with the places that fit best in the order of the points.

The closest place follows only from the flight since the start. It can change until the glider reaches the next point. A
late selection of the following point thus gives the same speed as an early one, for example after the glider missed a
zone. A corrected selection has no effect on the speed.

The earlier distance uses the present points and zones. A change of the legs after the next point thus does not change
the speed. When the distance to the finish is longer than 60 minutes ago, the speed is negative, for example after the
pilot goes back to an earlier point.

In an AAT, this speed is the growth of the [covered distance](#covered-distance-of-an-aat) in the last 60 minutes. The
earlier distance uses the flight up to that time, the present points and zones, and the present
[selections](#selections). A late selection thus gives the same speed as an early one. The speed is negative when the
covered distance became shorter.

### Arrows

An arrow on each side of the next point goes to the previous and to the next point. This is a
[selection](#selections), as with [**Fly here**](#points). After the finish, the left arrow selects the finish again.

- **From the start:** the right arrow accepts the last [start](#start) and has the same result as **Accept**. After a tap on
  the second leg, the second turnpoint is thus the next point. The panel hides the bar for a detected start and has
  no button of its own for it.
- **During a goto:** an arrow changes only the next point, and the guidance stays on the other target. This is different
  from **Fly here**. The panel then has the button **Fly task**, which makes the task the primary navigation target. The
  button also shows after **Stop navigation**, but not without a next point.
- **Without a navigation target:** an arrow also makes the task the primary navigation target.

The arrows ignore taps for 600 ms after the panel opens, after each tap, and after each change of the next point. A second
tap in turbulence, or a tap while the glider reaches the next point, then does not skip a point. During a [seek](replay.md#seek) in a
replay, they have no effect. A failed change shows an error in the panel.

## Progress

Task progress is the set of reached task points and their times. Progress and the
[next point](#navigation-target) are a function of the route, the fixes that the flight recorder records, and
the [accepted starts](#start) and the [selections](#selections) of the pilot. The result is the same in flight,
after an edit, after a restart of the app, and in a [replay](replay.md).

Only the next point can be reached. In an AAT, this also applies to the point after a reached
[area](#navigation-target). A start is an exception, because it can count again while the glider flies to a later point.
While the start is the next point, a start counts only when the pilot [accepts](#start) it.

Progress uses only the recorded fixes, in order. A fix without UTC, or a fix
that the recorder drops, does not count. A new recording resets progress. The
detector checks the straight track from each fix to the next one, so a
point also counts when only this track touches its zone. A track has no maximum
length, and a source change does not interrupt it. The limits of a zone belong to
the zone.

A fix that is a candidate for a [position jump](flight-data.md#position-jumps) has no
effect on progress and on the next point until the next fixes confirm it. If
the candidate was wrong, the task never uses it, and the track goes from the last accepted
fix to the next one. After the confirmation, the candidate and the fixes after it count with
their own times. The track over the jump does not count, so the glider does not reach a point
that only this track touches. When the glider is in a zone directly after the jump, it must
leave the zone and enter it again. Smaller position errors still count.

Each point counts with its [zone](#zones):

- **Start:** the glider crosses a start line in the direction of the first leg, or
  leaves another start zone.
- **Turnpoint and area:** the glider enters the zone. When the glider reaches the previous point while it is
  already in the zone, both count at the same moment. After an area, this is different: the pilot must
  [select](#selections) the point, or the glider must leave the zone and enter it again.
- **Finish:** the glider crosses a finish line in the direction of the last leg. Each
  other finish zone counts in the same way as a turnpoint.

A [message on the map](flight-view.md#reached-point) shows each turnpoint, each area, and the finish that the glider
reaches in flight.

When the glider reaches a point, the later points are no longer reached. A [return](#navigation-target) to a reached
area of an AAT and a [late selection](#selections) of an area are exceptions. A point that the pilot skips with a
selection stays unreached, and the points after it count. A glider that misses a zone by a small distance does not reach
the point.

In an AAT, the pilot can select an earlier area that has no time yet after a later one. The later points that the glider
reached after its first visit to the earlier area stay. A later area with an earlier time is in the wrong order. It then
counts only if the glider was in it again after this visit. Its new time has the same effect on the areas after it.

While the start is the next point, Updraft detects each start and [asks the pilot](#start). After that, a new start
counts at once in these cases:

- **The glider reached no other point.** The last start before the first other point counts, also when the pilot
  already selected a later point.
- **The task has no start yet,** also when the glider reached a point. For example, the pilot selected the
  first turnpoint before the start. This start removes the points that the
  glider reached before it. After the finish, it does not count any more.

All other starts are chance crossings on a later leg and have no effect. None of these starts changes the next
point.

The leg tells the forward direction of a line, also when the line has a fixed
direction. When all points are at the same place, a line does not count, and a sector
counts only with a fixed direction.

The times interpolate along the track from the UTC of its fixes. Updraft shows all times of the task in local
time, also in a replay, where the [clock](replay.md#controls) is in UTC.

Each route change derives progress again from the fixes of the current
recording, with the same rules. A change of a zone is also a route change. The fixes include the samples
that the core restored at startup. Competition start gates wait for competition rules.

## Navigation target

The navigation target of the task is its next point. At first, this is the start, until the pilot
[accepts a start](#start). When the glider reaches a turnpoint of a racing task, the following point becomes the next
one. After the finish, there is no next point. This clears primary navigation when it follows the task, also when a
route change makes the finish count. A separate goto remains unchanged.

In an AAT, an area stays the next point after the glider reaches it, because the pilot
decides how far to fly into the area. The time of the area stays while the glider flies out of it and into it again.
The following point becomes the next one in these ways:

- **Selection:** the pilot uses [**Fly here**](#points) or the [arrows](#arrows) of the task panel.
- **Entry:** the glider enters the next area. After the last area, it enters the finish zone or crosses the finish line.
  The point is then also reached. A forgotten tap thus has no lasting effect. An area gets the same time as after a
  [late selection](#selections). This is the time of the previous area when the glider was already in both.

The entry must come from outside. When the areas overlap and the glider is already in the next one, the area stays the
next point until a selection or a new entry. An area or a finish that the glider crosses before its turn does not change
the next point. It can count only after a [late selection](#selections).

The pilot can also select an earlier area again, for example to use the rest of the minimum time. All reached areas
keep their times, and the later ones stay reached. Only a reached finish goes away as soon as the glider is in the
earlier area. A chance flight through the finish zone thus does not end the task for good.

When a later point is already reached, an entry changes the next point only after the glider was in the earlier area
again. A circle at the edge of the zone that the glider just left thus does not cancel the return.

A route change derives the next point again. For example, the pilot flies to the second point and inserts a
point before it. The inserted point becomes the next one. If the second point stayed the next one,
the pilot could miss the inserted point, and Updraft would not detect the finish. A
point that the pilot inserts behind the glider also becomes the next one.

In an AAT, only a selection or an entry leaves an area. For example, the second area became the next point by an entry,
and the pilot inserts a point between the first and the second area. The first area then becomes the next point again. The
removal of an area can have the same effect. The pilot then goes on with the arrow of the task panel.

### Start

The next point stays the start until the pilot changes it, because a pilot often crosses the start line several
times before the departure. Updraft detects each start and shows a [bar on the map](flight-view.md#detected-start)
with its time.

- **Accept** makes the first point after the start the next point, with effect from the time of the start. A late
  tap thus gives the same result as an early one, if the glider did not start again in the meantime. For example,
  after a tap on the second leg, the first turnpoint is reached, and the second one is the next point.
- **Ignore** hides the bar until the next start. Updraft does not remember this after a restart, for a task that
  the pilot opens again, or after a [seek](replay.md#seek) in a replay, so the bar can come back.
- **Another point:** when the pilot goes from the start to another point with [**Fly here**](#points) or the right
  [arrow](#arrows) of the task panel, Updraft first accepts the last start, also when the bar is hidden. Without a start
  since the start became the next point, the earlier start and the reached points stay.

Only the last start counts. The task begins with it and without the points that the glider reached before it. To
start again, the pilot selects the start. The earlier start and the reached points stay until the pilot accepts
the next one.

The bar goes away when the glider crosses the line in the opposite direction or enters the start zone again. The
next start shows it again.

Updraft shows the bar only in these conditions:

- The glider is [airborne](flight-state.md). A provisional landing changes nothing, because it can be a hover.
- The task is the primary navigation target.
- The start was not during the [launch](flight-state.md). The bar thus waits until Updraft confirms the release.
  When the release stays unknown, the bar shows each start after the takeoff.

Updraft still detects a start during the launch, so a wrong launch detection cannot prevent a start. A launch
through the start zone can thus give a false start when the pilot goes to another point. The
[task panel](#task-panel) shows the time of this start.

An accepted start contains no point. After a route change, the first point after the start is thus still the next
one from the time of the start. When the glider did not start with the new zone, the next start counts at once. An
ignored start stays hidden after a route change.

### Selections

The pilot can skip ahead or return to an earlier point with [**Fly here**](#points) or the [arrows](#arrows) of the task
panel. A selection that goes on from the
start accepts the last [start](#start), and the task then begins again. Except for this and for an area, a
selection does not change the points that are already reached. When the pilot selects a turnpoint while the glider is in its zone, the glider
must leave the zone and enter it again to reach the point.

The pilot can select an area of an AAT too late. The area then counts if the glider was in it after the last reached
point before it, also when the glider left it again:

- **Time:** the area has the time of the first entry after this point. If the glider was already in the area when it
  reached this point, both have the same time.
- **Without an entry:** the area counts only when the glider is in it at the selection, with the time of the last
  recorded fix. This applies without a reached point before the area, and after a confirmed
  [position jump](flight-data.md#position-jumps) into it.
- **Already reached:** its time does not change.

The pilot can select the finish too late, for example after a missed turnpoint. The finish then counts at once
if the glider is in its zone or already crossed its line. The time is that of the last entry or crossing. It must
be after the start and not before the last reached point. If the glider was already in the finish zone at the last
reached turnpoint or area and did not leave it, the finish has the time of this point. Without a reached point, the
finish does not count at once.

When the glider was in an area again after a [return](#navigation-target), an earlier crossing of a finish line does not
count any more. The glider must cross the line again. In another finish zone, the finish gets its earlier time back when
the glider did not leave the zone. A wrong tap on an arrow thus does not lose the finish there.

After the finish, the pilot can select the finish again, for example for the guidance from the edge of its zone
to the airfield. The finish then keeps its time. In this case, and when the finish counts at once, it stays the
next point until the pilot selects another one.

Updraft remembers each selection with its time. This is the UTC of the last recorded fix. A selection of the
point that is already the next one is not remembered. After a route change, the selections apply again:

- A selected point stays the next one, also when the pilot inserts a point before it or changes the order.
- When the pilot removes the selected point, the selection applies to the following point. If the glider already
  reached this point, or if no point follows, the selection has no effect.

Each task has its own selections and accepted starts, and a [copy](#copy-of-a-task) also gets them. Only those from
the current flight recording apply. After **New flight**, and when a new recording starts by itself, the next point of
each task is thus the start.

Without a flight recording, a selection is not remembered. For example, this applies after **New flight** or
before the first GPS position. The first recorded fix makes the start the next point. A route change also does this.

### Primary navigation

The task becomes the primary navigation target when a route change takes it from fewer than two
points to two or more, for example when the pilot adds the second point. An undo or a redo can also
do this. An opened task with a next point also becomes the target, and so does the task after a tap on an
[arrow](#arrows) of the task panel. Another navigation target stays, so the pilot can plan a task during a goto. If
the pilot stopped the navigation, an edit of a task with at least two points does not start it again. A task
without a next point does not become the target.

A route change that leaves fewer than two points clears primary navigation only
when primary navigation follows the task. A task pin stays. It has no guidance until the
task has two points again.

## Storage

A free point has no elevation of its own. When the [offline terrain](terrain.md) covers its place,
Updraft stores this elevation with the point. Otherwise, Updraft adds it as soon as such terrain data is
there and the task is open. After this, it stays the same until the pilot moves the point, also when the terrain data
changes. The next point needs it for the [arrival margin](navigation.md#target-lifetime), and the finish for the
[arrival height](#arrival-height) of the task.
A waypoint with an [unknown elevation](waypoints.md#unknown-elevations) follows the current
terrain data instead.

The core owns all tasks, and the progress and the navigation target of the open one. The rules of a task are
the rule set, the minimum time of an assigned area task, the maximum height and the maximum ground speed at the start,
and the minimum finish height. The file `tasks.json` stores all tasks and which one is open. A stored task has an ID, the route, the rules, the [selections](#selections), the accepted
[starts](#start), the [manual targets](#manual-targets), two times in UTC of the device clock, and a name if the pilot
gave it one:

- **Last edit:** the time of the last change of the points, the zones, or the rules, or the time of the
  [copy](#copy-of-a-task).
- **Declaration:** the time when the pilot last changed the points or opened the task. The
  [IGC file](igc-log.md#task) contains it. A change of only the rules or a [zone](#zone-of-a-point) does not
  change it, because the IGC file does not contain them.

A new name, an accepted start, a selection of the next point, a moved target, a restart, and a retry after a failed save
change neither of them.
Different tasks can have the same name. Invalid points are left out, and the other points stay. A point with an
invalid zone also stays, and it gets the zone of the rule set. An invalid rule set becomes Racing with the zones
of DAeC SWO, and an invalid minimum time becomes 3 hours. An invalid limit for the start or the finish is
left out. A task with an invalid name has no name. Another task that is not open is left out when it has no ID or no valid point. An
invalid selection, accepted start, or manual target is left out. Updraft logs a warning for each invalid value,
and the app shows no message. When Updraft cannot read the file at all, it renames the file to `tasks.json.broken`
and starts with one empty task. The task file `task.json` of an earlier version is not used. After a restart, the
core derives progress from the restored flight recording, the stored accepted starts, and the stored selections. The next point, the start,
and the reached points are the same as before. A failed save retains live state and exposes a retry
action that saves the current route without repeating an edit.

The file also stores the [task at takeoff](#task-at-takeoff) while the glider is in the air. This is a copy of the
open task from the moment when the [flight state](flight-state.md) changes to airborne, also when this is
provisional. An empty task gives no copy.

- A confirmed landing, a takeoff that disappears again, and **New flight** remove the copy. A provisional landing
  keeps it, because it can be a hover.
- A restart in flight keeps the copy. When the flight recording is too old for the same flight, Updraft removes
  it.
- When a flight recording starts in the air, the copy is the open task at the time when Updraft detects the flight.
- The IGC log has its own rule for the [task that it declares](igc-log.md#task). The two can differ after a takeoff
  that disappears.

A [replay](replay.md) starts with a copy of the open task without its selections and accepted starts, and it has its own progress. It
has no other tasks. The
task editor then has the title "Replay task" and a note. Changes do not reach the task of normal mode, and the
task file does not change. Each replay has [undo steps](#undo-and-redo) of its own. After the replay, the
steps of normal mode are there again.

Task import and record validation require later slices. Physical Android
lifecycle and in-flight readability checks remain open.
