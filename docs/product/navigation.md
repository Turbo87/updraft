# Goto navigation

Status: Current behavior

Goto has one primary target. [Ordered tasks](tasks.md) can also supply primary
guidance. A goto does not change the task progress. A pilot can select a waypoint, a map position,
or a traffic aircraft. A new selection replaces the current target.
Navigation continues until the pilot selects another target or uses **Stop
navigation**. Passing a target does not stop navigation. [Task
navigation](tasks.md#navigation-target) also stops at the finish, when a
route change leaves fewer than two points, when the pilot removes the open task, and when the pilot opens a
task without a next point, such as a new task.

## Selection and display

Waypoint details, map inspection, and traffic details provide navigation
actions. Selection returns to the Flight View and preserves the map camera
and follow setting. The target bar reserves space above the map. The ten
instrument boxes remain unchanged. Selecting the bar opens the navigation selection screen. While the
task is the primary target, the bar opens the [task panel](tasks.md#task-panel) instead, and the pilot opens the
navigation selection screen from the Main Menu. Each row of this screen opens details.
A separate navigation-arrow button selects guidance. Pin buttons change pins
without changing primary navigation. The screen also provides the stop action.
Recent targets retain the latest 30 distinct standalone goto selections and
unpinned targets across restarts. Selecting or unpinning a target moves it to the
top. Waypoints retain snapshots, map positions retain coordinates, and traffic
retains only IDs. A recent traffic target shows its [name](traffic.md#names), or its ID
without a known name. A name that arrives later replaces the ID. The target keeps its last
known name until the app restarts, also after it leaves the traffic or the pilot turns WeGlide
Live traffic off.
Task selections and task unpinning do not enter this history.

The bar shows direct distance and bearing relative to ownship ground track.
If ground track is unavailable, it shows true bearing with a `T` suffix.
At less than 50 m from the target, a dash takes the place of the bearing. The direction is
of no use there, for example while the [target](tasks.md#targets) of an AAT area moves with the glider.
Missing ownship position makes bearing and distance unavailable. Stale
ownship position makes guidance stale. The map shows a target marker and a
course line when the required positions are available.

Waypoint and map targets show an arrival margin when the calculation inputs
are available. The calculation uses fused MSL altitude, the current glide
polar, MacCready setting, available wind, target elevation, and arrival
reserve. It uses the same calculation as waypoint arrival labels. Missing
wind uses calm air. The margin does not establish terrain clearance along
the route or landing suitability.

## Target lifetime

A waypoint target retains its selected name, coordinates, and elevation.
Source replacement, removal, or deactivation does not change this snapshot.
When the waypoint has [no elevation](waypoints.md#unknown-elevations), the arrival margin uses the
current terrain elevation. Without terrain data, the arrival margin is unavailable. An elevation of
0 m can also be unknown. The arrival margin then uses the current terrain elevation when it is
clearly higher.
Selecting the waypoint again uses its current data.

A map target retains coordinates. The shell samples offline terrain for its
MSL elevation. Missing terrain leaves the arrival margin unavailable.
Bearing and distance remain available. Terrain inventory changes trigger a
new sample. A result for different target coordinates cannot change the
current arrival margin.

A [free point](tasks.md#storage) of the task keeps the first elevation that the terrain
gives for it. Without one, the arrival margin of the task is unavailable while this point is the next one.
In an AAT, task navigation goes to the [target](tasks.md#targets) of the next area. When this is not the center of the
area, the arrival margin uses the terrain elevation at the target.

A traffic target follows its ID, also when its source changes. The bar shows
relative altitude instead of arrival margin. Missing target or ownship
altitude makes this value unavailable. A direct report becomes stale after five
seconds, and a WeGlide Live report after 60 seconds. The bar shows the age of its position report.
The selected report remains available during the session after the ordinary
traffic list removes it. Fresh reports resume live guidance.

## Persistence and ownership

The core owns the selected target and calculates guidance. The frontend
sends select and stop commands and displays the navigation topic. The shell
handles storage and terrain access.

The shell atomically replaces the saved target after selection, replacement,
or stopping. It restores waypoint snapshots and map coordinates on startup.
For traffic, it saves only the ID. It does not save a traffic position,
altitude, name, or observation time. After restart, traffic navigation shows the
[name](traffic.md#names) from the known sources. Without a name, it shows the
target ID. A small `(n/a)` suffix indicates that no report is available. Guidance
and the course line remain unavailable until a report arrives.

A save failure leaves the active navigation choice usable. The selection or
stop screen reports that the choice was not saved and that a previous target
can return after restart. The pilot can retry the action. An invalid
saved target is not restored. Invalid recent targets are left out, and the other ones
stay. The shell logs each invalid value.

## Later work

[Pinned targets](pinned-targets.md) provide independent target monitoring.
Competition tasks, record flights, casual flight goals,
and emergency behavior require separate scope and design work. They are
not part of goto navigation.
