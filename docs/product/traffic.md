# Traffic

Status: Current behavior

Updraft accepts FLARM `$PFLAA` reports from enabled external devices. These are direct
reports. It also requests [WeGlide Live reports](#weglide-live-reports) from the internet. The core
converts relative reports to absolute targets, stores them by identity, and
publishes traffic updates. The frontend renders those targets on the map and in
inspection routes.

Updraft also accepts periodic `$PFLAM,U` identity messages when a device sends
them. It does not enable FLARM Messaging or change device settings. Missing
messages do not produce warnings or diagnostics.

## Observation

A usable report requires a target identity and relative north and east
positions. The core converts the relative position with an ownship position.
It first uses a position from the same external device. It falls back to the
currently displayed GPS position.

The target MSL altitude requires relative vertical distance and an ownship MSL
altitude. The core first uses same-device altitude and then displayed GPS
altitude. Correction can replace these position and altitude references as
specified below.

Traffic is a merged domain. It does not use flight-data source selection. Two
devices that report the same [identity](#identity) update the same target.

A target stores its identity, absolute position, optional MSL altitude,
aircraft type, optional track, optional ground speed, FLARM alarm level, and
freshness state. Reports update this data subject to the horizontal position
acceptance rules below.

The core caches the registration, the pilot, the aircraft model, and the competition ID
from periodic FLARM Messaging sentences. This broadcast identity is the first source of
the received [names](#names) of a target, including a target with `no_track` set. An update of
the broadcast identity publishes an active target again without changing its report age. The
cache lasts for the current application session.

## FLARM correction

The experimental FLARM position correction defaults to enabled. The Traffic
settings page can disable it for devices that use a different reference model.
The setting is stored across restarts. Missing stored values enable it.
Correction applies to FLARM-source reports and older reports without a source
field. Other reported sources use the uncorrected calculation.

With correction enabled, the core identifies one-second traffic cycles from
RMC/GGA timestamps and PFLAU/PGRMZ order. Traffic before the next cycle marker
uses the preceding cycle's RMC fix, even if a newer GPS sentence has arrived.
The core projects that fix two seconds along its reported ground track and
speed before adding the relative traffic position.

Altitude correction uses the cycle's GGA height and its change from the
preceding GGA fix. Both GGA fixes must be fresh and one to three seconds apart
in GPS time. The core projects that height two seconds before adding the
relative traffic height.

If a cycle marker is missing, a repeated target can identify the next cycle.
The target must have reported a position while GPS time matched the active
cycle. Its next position report advances the cycle if GPS time has advanced by
exactly one second. The core switches both position and altitude references.
A first report from another target still uses the preceding cycle. Repeated
reports without GPS progress do not advance the cycle. This inference adds no
delay and does not revise reports accepted before the repeated target arrives.

The decoded target is a prediction for two seconds after the cycle timestamp.
The core uses the target's reported ground velocity and climb rate to move it
back to the latest same-device GPS timestamp. A report before the next GPS fix
moves back two seconds. A report after that fix moves back one second.
Horizontal correction requires target speed and track. Zero target speed needs
no track. Vertical correction requires the target climb rate.

Each device retains the latest projected position, raw and projected GPS
altitudes, and active-cycle references. New GPS fixes leave the active references
unchanged until the traffic cycle advances. Correction requires an exact cycle
match and a reference received less than three seconds ago.

Horizontal and altitude correction are independent. Missing altitude history or
climb rate uses the uncorrected altitude calculation. Missing horizontal
references or motion fields use the hold and fallback rules below. Disabling
correction permits the uncorrected calculation for both components.

Device runtime resets, connection changes, backward GPS time changes, and stale
input gaps clear the reference history. Midnight retains continuity. A setting
change affects subsequent reports and resets climb histories. The correction
does not shift ownship, pressure altitude, or reception time.

This model comes from one recording. It remains experimental until other
devices have been checked. Its predicted positions do not establish exact
sentence transmission times.

## Position acceptance

A target's position and altitude change only when a new traffic-position report
arrives. GPS fixes update the reference for later reports. They do not move
stored targets or add climb samples.

With FLARM position correction enabled and available, the core accepts the first
horizontal position for each target GPS timestamp immediately. Later reports for
the same timestamp retain that position and track. They still update report age,
ground speed, alarm level, and other target data. This prevents position
revisions at one time from appearing as flight movement. Some discarded
revisions can be more accurate.

The displayed track follows the bearing between accepted positions at advancing
GPS timestamps. Steps shorter than 5 meters and report gaps of 5 seconds or more
use the reported track instead. The first accepted report also uses reported
track. Clock rewinds, source changes, connection resets, and changes to the
correction setting start a new position sequence. Old targets lose their position
history.

This policy adds no buffering and no movement between reports. It does not change
reported velocity, altitude correction, or energy compensation.

If a corrected target temporarily loses its ownship reference or required motion
fields, the core holds its horizontal position and track. Reports still update
freshness, alarms, and other target data. The hold ends when correction recovers
or the accepted position reaches two seconds of age. Reports without a usable
reference do not extend this limit. After the limit, reports use fallback
coordinates. Recovery can produce a catch-up step after the held interval.

Targets without a prior corrected position use fallback coordinates immediately.
Disabling correction or changing the source also permits immediate updates.
The hold does not cross connection or position-history resets.

The [traffic trails](#trails) contain only accepted positions. A report for the same GPS
timestamp, a held position, and a metadata update add no point and replace no point.

## Identity

The identity of a target is its 24-bit address. FLARM and ICAO addresses share one
address space, so reports with either type and the same address are one target.
Random and other ID types keep their type in the identity. These targets stay
separate from a target with the same 24-bit value.

The frontend ID is a stable string. It is the address with six hexadecimal digits,
such as `ABC123`. A random or other ID type adds a prefix, such as `random:ABC123`
or `other:7:ABC123`.

The core resolves addresses through the United FlarmNet database. Lookup uses the
six-digit hexadecimal value and ignores letter case. Random and other ID types are
excluded.

Database replacement refreshes current targets without changing their report age or stale
state.

## Names

The core publishes one value for each name of a target and for its frequency. An
[entered value](#entered-values) comes before all received values. For the received values, the
first source with a value wins:

| Value                        | Sources                                                  |
| ---------------------------- | -------------------------------------------------------- |
| Competition ID, registration | Broadcast identity, aircraft database, WeGlide Live name |
| Pilot, aircraft model        | Broadcast identity, aircraft database                    |
| Frequency                    | Aircraft database                                        |

The core does not know the pilot from [WeGlide](#data-from-weglide). Only the details show it, for a
target without another source of a pilot.

WeGlide Live sends one name for each target. This is the competition ID, or the registration of a
glider without a competition ID. A competition ID in the aircraft database has at most three
characters. Thus a WeGlide Live name with up to three characters is a competition ID, and a longer
name is a registration.

The last WeGlide Live report sets or removes the WeGlide Live name of a target, also while the
target uses [direct data](#weglide-live-reports) and also if the position in the report is not
newer. If the core uses only the name of a report, a changed name publishes the target again without
a change of its position or its report age.

Some sources have the same text as the competition ID and as the registration. Such a text
counts only as the competition ID with up to three characters, else only as the registration.

The short name of a target is its competition ID, else its registration.
[Navigation](navigation.md), pins, and recent targets show this name, or the ID of a target
without a name. Recent targets, and a navigation target or a pin without a name in its last
report, also use the last WeGlide Live name of a target that is not in the traffic anymore, and of
all targets after the pilot turned WeGlide Live traffic off.

## Entered values

The pilot can enter the competition ID, the pilot, the registration, the aircraft model, and the
frequency of a target, and a note about it. An entered value replaces the received value on the
map, in the results, in the details, and for navigation, pins, and recent targets. The rule that
a text with up to three characters is a competition ID applies only to received values.

The core stores the entered values in the record of the [radio ID](../../CONTEXT.md), together
with the color of a [buddy](#buddies). A target with a random or other ID type has no entered
values, because its ID can change. An edit does not change the color, and a new color does not
change the entered values.

The core does not store a value that is equal to the received one. Thus a later correction of the
aircraft database still arrives. During a [replay](replay.md), the comparison uses the values that
the replay received. A frequency is equal in each notation, for example `123.5` and `123.500`.

An entered value stays when the received value becomes equal to it later. The received value can
change again, for example when the FLARM device of the aircraft transmits a name on only one day.
The next edit of the same aircraft then removes the equal value.

The [details](#inspection-and-details) have an "Edit data" row, which opens a form with a field
for each value. The row lists the fields that the pilot changed, without a value that is equal to
the received one. The row is disabled for a target that left the traffic, because the core
publishes no new names of it. An open form then stays open.

Each field of the form shows the entered value, else the received value. An empty field uses the
received value and shows it as a placeholder. A field with another value than the received one
shows the received value and its source below: FLARM, FlarmNet, WeGlide Live, or WeGlide. The form
follows a new received value, except in a field that the pilot changed since the form opened. The
pilot from [WeGlide](#data-from-weglide) is a received value in the form, if no other source has a
pilot. The core does not store it unless the pilot enters a name.

The frequency must be at least 118 MHz and less than 137 MHz. The form accepts a decimal comma and
shows an error for another text.

With each target, the core also publishes its received values and the source of each one.

## Own aircraft

Updraft hides the own aircraft from the traffic. A target is the own aircraft in one of
these cases:

- Its address is a [radio ID](../../CONTEXT.md) of the active aircraft.
- Its identity is the one that an enabled external device transmits. The core reads it
  from the `ID` message of `$PFLAL`. Not all FLARM devices send this message, and
  Updraft does not request it. The core forgets the identity when the pilot disables,
  edits, or deletes the device.

The core continues to store reports for a hidden target but does not publish them. The
target appears again when neither case applies anymore. Navigation and pins to a hidden
target continue.

The traffic details of a target with an address have a "This is me" switch. It adds the
address to the radio IDs of the active aircraft without a confirmation. The details stay
open, and a second tap removes the address. After that, the pilot can remove the address
on the [identity page](aircraft.md#identity-page) of the aircraft. Targets with a random or
other ID type do not have the switch, because their ID can change.

## Buddies

The pilot can mark a target as a buddy with a color. There are ten colors: green, blue, yellow,
violet, pink, cyan, white, grey, peach, and red. They are paler than the red and the orange of
climbs and warnings, and than the magenta of the [open target](#open-target-on-the-map). Only
the blue is a stronger color. It is darker than the light blue of sink, because a pale blue
would look like it.

The core stores one record for each [radio ID](../../CONTEXT.md). A record has the color of a
buddy, or the last color of a removed buddy, and the [entered values](#entered-values). A target
with a random or other ID type cannot be a buddy, because its ID can change. A record stays
without a time limit, also while its target is not in the traffic.

The [details](#inspection-and-details) of a target have a "Buddy" row with four colors and a
button for all colors. A tap on a color marks the target as a buddy, and a tap on the selected
color removes the mark. The first color is the current or the last color of this target. The next
ones are the colors with the largest number of other buddies, and then the order of the list
above. The order
does not change while the details are open, because a color that moves under the finger would
cause a wrong tap. Only a color from the dialog moves to the first place.

The button opens a dialog with the names of all colors, and "Remove buddy" for a buddy. The
competition ID in the details keeps its neutral color.

On the map and in the results, a buddy has a [ring](#rings-of-buddies) in its color around its
symbol.

The `trafficRecords` topic publishes all records, and not only those of the received targets,
because the order of the colors depends on all buddies. A change in a [replay](replay.md) also
applies to normal mode and is saved.

The Tauri shell stores `traffic_records.json` in the application configuration directory. A
missing or unusable file loads no records. Updraft ignores a record with an invalid radio ID and
each invalid color and entered value.

The records belong to the device and not to the [pilot](pilot.md).

## WeGlide Live reports

The core accepts reports from WeGlide Live in addition to the direct reports from external
devices. WeGlide Live combines several sources, such as the Open Glider Network (OGN), the GPS of
phones, ADS-B, and satellite or cellular trackers. A report does not tell the source of its
position, so Updraft shows "WeGlide Live" as the receiver. A WeGlide Live report contains the
address, a name, the position, the MSL altitude, the track, and the climb. It has no address type,
aircraft type, or speed. A WeGlide Live report and a direct report with the same address are one
target.

The [WeGlide Live name](#names) of a target does not depend on the source of its other data.
Position, altitude, track, ground speed, and climb of a target always come from the same source:

- A direct target keeps its data while its last report is less than five seconds old.
- After that, a WeGlide Live report replaces the data if its position is newer.
- The next direct report takes over again. A direct report without a position does not
  replace anything.
- A WeGlide Live report replaces the data of an earlier WeGlide Live report only if its position is
  newer.

The WeGlide server sends only gliders, so a WeGlide Live target is a glider. A known aircraft type
from an earlier direct report stays. A WeGlide Live target has no warning and no ground speed.
Updraft does not derive a ground speed from WeGlide Live positions.

The age of a WeGlide Live position is the difference between the server time of the response and the
time of the position. It does not depend on the clock of the device. The core ignores a
report with a position that is at least one hour old, also its name.

The symbol jumps when the source changes. The map does not show the source.

## Requests for WeGlide Live reports

The shell requests the reports from the WeGlide Live API. A [setting](settings.md) turns WeGlide
Live traffic off. Each request contains a bounding box:

- The first box is the visible map plus 5 degrees on each side.
- The second box covers about 30 km in each direction around the ownship. The shell requests
  it only when the first box does not contain it.

Each edge moves outward to the next 0.1 degrees, so that the center of a box does not show
the exact position of the ownship. The frontend reports the visible map at most once per
second. After Android closes the activity, the shell continues to use the last visible map.

During a [replay](replay.md), the visible map does not select an area, because it shows
another flight. The requests for normal mode then cover only the second box. The replay
gets no WeGlide Live reports.

The shell sends the requests every 3 seconds, and every 10 seconds while the app is in the
background. Desktop platforms have no background state. The requests pause while the
[network state](../architecture.md#network-state) is unavailable, and resume immediately when
the network returns. They continue in the unknown and unvalidated states.

A request has a 10-second timeout and a 4 MiB limit for the decompressed response. The shell
rejects a response without a valid `Date` header, because the position ages need the server
time. After a failed request, the known targets stay and become older. The shell logs the first
failure as a warning and does not notify the pilot. The failure ends when the requests for all boxes
succeed.
The [Developer page](settings.md#weglide-live-traffic) shows whether the requests work.

The shell skips a report that it cannot read, for example a report without an altitude, and uses the
others. If it cannot read any of the reports, the request fails, because the format has probably
changed. The shell also skips a report without a valid address or position, but such reports alone do
not make the request fail.

The About page credits the Open Glider Network and WeGlide.

## WeGlide requests

WeGlide has more data about many gliders than a WeGlide Live report. The shell requests the flight
of today and the pilot of a single glider from the WeGlide Live API:

- The flight has the takeoff time, the airfield, the scored distance, and the average speed. A
  glider without a takeoff has no flight.
- The pilot has a name, and usually a profile picture. Most gliders have no pilot, because this
  needs a WeGlide account that is linked to the glider.

The API has no request for the flight and the pilot of one glider. It returns all gliders of today whose last position on
WeGlide is in a bounding box, also a long time after the landing or the last contact. The box covers
about 30 km in each direction around the last known position of the target, because WeGlide often
receives no position while a glider flies 10 km to 30 km. The edges move outward to the next 0.1
degrees, as for the [requests for WeGlide Live reports](#requests-for-weglide-live-reports).

Another request returns the record of one glider with the positions of its last flight today and their
altitudes, about one for each second. The shell makes a flight track from it:

- A time of more than 20 seconds between two positions is a gap, as in the [trails](#trails). Many
  records have gaps of more than 10 minutes.
- The shell omits positions on an almost straight line with a constant speed and climb. The track
  stays within 10 m of each omitted position and of its altitude. Thus a long flight has about 6,000
  positions instead of 30,000, and its circles stay round.

As for the WeGlide Live reports, the shell skips a glider or a position that it cannot read, and the
request fails if it cannot read any of them. A target that the shell cannot read counts as a glider
that WeGlide does not know. A skipped position is a missing position, so it can cause a gap.

The shell stores the last track of each glider in `flight-tracks.sqlite` in the app data directory, so
that the frontend can show it at once when the pilot opens the same details again, also after a restart:

- The shell keeps up to 50 tracks. It first deletes the ones with a negative age, and then the ones with
  the oldest responses.
- It deletes a track that is older than 6 hours when it next reads or stores a track.
- An answer without positions deletes the track of the glider, but a failed request does not.
- The age of a track comes from the clock of the device. If this clock went back since the response, the
  age can be negative. The track then still shows, but counts as old.
- If the database is damaged or has a newer version than Updraft supports, the shell logs a warning and
  deletes it. If the shell cannot open the database, it logs a warning and stores no tracks until
  Updraft starts again.
- The database contains only positions from WeGlide, and no positions that Updraft received.

A record needs up to 0.4 MB of mobile data, also for a reload, because the API has no request for
only the new positions.

The shell sends no request during a [replay](replay.md), and no request for a glider while the
[network state](../architecture.md#network-state) is unavailable. A request has a 10-second timeout,
and 30 seconds for a record. The limits are 1 MiB for the decompressed list of gliders, 8 MiB for a
record, and 128 KiB for a profile picture. The shell logs a failure as a warning, without the box, the
address of the glider, and data of a pilot.

## Freshness

A new report marks a target as current. A direct target becomes stale five seconds after
its last report. The core then publishes it once with `stale: true` and without its
warning. A WeGlide Live target does not become stale after five seconds, because WeGlide Live
positions are normally some seconds old when they arrive.

When its position is 60 seconds old, each target becomes old and stale. An old position does
not show where other aircraft are now, but it still shows where they found lift. The core
publishes an old target again each minute, so that clients can show its age. One hour after
its last position, the core removes the target.

Each published target contains the age of its position at the time of the publication. It
also contains the time of its position on the monotonic clock of the core. This time changes
only with a new position, so clients can tell a new position from a repeated publication.

Each published target also counts the changes of its altitude source. The source changes
between direct and WeGlide Live reports, to another reporting device, and to another ownship
altitude. Such a change can move the altitude by a step, which is not a climb. While the ownship
altitude is too old for the [climb estimates](#climb-estimates), each altitude of a direct target
counts as a change, because the movement of the ownship makes it wrong.

A newer report before removal replaces the stale target and clears the stale
state. Tick inputs apply stale and removal transitions.

## Climb estimates

The core publishes a normalized EMA with a 10-second time constant and 20-second
and 30-second climb averages. A fourth estimate smooths height with a 5-second
time constant, then calculates a 20-second window average. Its first sample seeds
the height filter. It keeps separate filtered height history.
The reported FLARM climb rate only aligns target altitude in time. The core
derives climb estimates from the aligned altitude samples.
All estimates use target MSL altitude. Ownship altitude must satisfy the existing
three-second freshness rule before it can supply an estimator sample.

Corrected altitude samples use GPS intervals for the averages and filters.
Reception time still controls history expiry and target freshness. Changing
between GPS and reception intervals resets the estimator. Backward GPS time or
a sample gap longer than 60 seconds also resets it. Repeated sample times do
not add another measurement.

When energy compensation is enabled and FLARM provides ground speed and track,
the core estimates target airspeed
by subtracting current ownship wind from the target ground-velocity vector.
It adds the airspeed energy-height change to the altitude change before averaging.
This estimates total-energy climb without a target polar or sink-rate correction.
Both velocity endpoints use the same wind estimate to avoid energy offsets from
wind updates. Reported velocity uses its report timestamp.

When either reported velocity field is missing, the core derives both components
from consecutive absolute target positions. Ownship motion is included in that
reconstruction. Both position references must be fresh and use the same source.
The reception interval must be positive and at most five seconds.

Derived velocity represents the midpoint of its position interval. The core
interpolates altitude to the velocity timestamps. It delays the compensated result
by half the latest derivation interval, at most 2.5 seconds. This midpoint estimate
is approximate during turns. Missing derivation inputs use raw climb and flush any
pending altitude change once. Reported velocity is preferred when both fields return.

Compensation requires current wind, horizontal separation at most 10 km, and
absolute vertical separation at most 1,500 m. Missing velocity or geometry, or
stale wind, uses raw altitude change. Compensation and raw climb share continuous
averaging history. Recovery establishes a new velocity baseline before compensation
resumes. Switching modes does not add or remove an energy-height offset.

The window averages use partial history and interpolate altitude at the window
boundary. The shared core climb module keeps window history separate from the
EMA's previous sample, weighted sum, and weight. The EMA normalizes its accumulated
weight during startup. Both algorithms weight intervals by their duration.

WeGlide Live targets use the same estimates, calculated from their altitudes and the times of their
positions, without energy compensation. The estimates of direct and WeGlide Live targets never
share samples, so each change of the source starts new estimates. Until the first estimate,
a WeGlide Live target shows the climb from the report.

Missing usable altitude makes the published estimates unavailable without
refreshing averaging history. Reception gaps through 60 seconds use the altitude
change across the gap. Longer gaps reset the estimates. A change of reporting
device or ownship altitude source also resets them. Duplicate or older samples
do not change averaging state.

Averaging history expires after more than 60 seconds without usable altitude. The next
sample after a reset establishes a baseline. A subsequent sample produces the first
estimates.

The map shows the selected climb estimate and defaults to the smoothed 20-second average.
The Vario settings page selects the shared climb averaging method.
Map labels show a climb only for unknown traffic, gliders, hang gliders, and
paragliders. The labels of other traffic types show the name and the altitude.

## Topic updates

A new subscriber receives one complete traffic snapshot. Later reports use
deltas with ordered upserts and removed IDs. Database replacement publishes a new
snapshot when the information attached to existing targets changes. A report with a
new position time produces a delta, also if the position is the same. Thus the age in the
frontend stays correct.

The frontend store replaces all entries for a snapshot. For a delta, it applies
upserts and then removals. Store subscribers receive the update after the store
is current.

A change of the ownship position, the ownship altitude, a label setting, or a buddy
rebuilds the MapLibre source. Thus the relative altitudes and the rings stay correct
when no traffic report arrives.

If an incremental MapLibre source update fails, the frontend logs a warning and
rebuilds the source from the complete traffic store. It does not report success
while leaving the map source partially updated.

## Map presentation

MapLibre uses one GeoJSON point per target. The feature contains the ID,
aircraft type, FLARM alarm level, stale state, optional track, optional buddy color, and
the parts of the label.

Symbols use aircraft-type icons. Directional targets rotate with the map track.
Balloons and targets without track use fixed symbols. The symbols are smaller at
low zoom levels.

Each symbol has a dark outline, because a white symbol has little contrast with the
map. The outline is thinner at low zoom levels, but it stays visible at the lowest
level. The outline of a stale target is thin and has the same width at all zoom
levels.

FLARM alarm level controls symbol color. Without a warning, the symbol is white.
A target with a warning has a larger symbol than the other targets. Targets with a
higher warning level are above the symbols and labels of other targets. Stale
targets use reduced opacity.

The label is one line below the symbol, such as `AB +290 m +1.2`. Labels can
overlap. The label has three parts:

- The name is the [short name](#names) of the target. It appears from zoom level 8.
- The altitude uses whole numbers in the selected altitude unit. It appears from
  zoom level 9.
- The climb is the selected climb estimate. It also shows sink. It has no unit. It
  has one decimal place for m/s and knots, and is a multiple of 10 for ft/min. It
  appears from zoom level 10.

The label omits a missing part. Stale targets show no climb.

Targets closer than the relative altitude distance show their altitude relative
to the ownship MSL altitude, with a sign. A difference that rounds to zero has no
sign. Other targets show their MSL altitude without a sign. With a distance of 0,
all targets show the MSL altitude. Without an ownship position or MSL altitude,
all targets also show the MSL altitude. A stale ownship altitude still gives a
relative altitude. The distance is a [setting](settings.md), with a default of
10 km.

The climb is bold. It is grey from -0.3 to +0.3 m/s. Stronger climb blends from
amber to red, and stronger sink blends from light blue to indigo. The blends end
at 5 m/s.

Warnings take priority over the climb colors. With a low warning, the climb of the
target has no color. With an important or urgent warning, the climb of all other
targets has no color, and the [rings of buddies](#rings-of-buddies) are muted, so that the
warning is the only strong traffic color on the map. The
target with the warning shows its complete label at every zoom level. This label is
bold and has the color of the symbol, so that the pilot finds it between other labels.

An old target is a grey dot below all other traffic. From zoom level 8, its label shows
the name and the age of the position, such as `AB 12 min`. It shows no altitude, climb, or
direction.

A target matches a selected map point within 24 pixels of its position. A
[map option](settings.md#map-options) can make this hit area visible.

## Rings of buddies

A [buddy](#buddies) has a ring in its color around its symbol. The ring has a dark edge on both
sides, because the light colors have little contrast with the map. The rings are below all
symbols and labels. A ring grows with the symbol, and it fits inside the magenta ring of the
[open target](#open-target-on-the-map).

The ring of a stale target fades with its symbol. An old target has a small faded ring around its
dot.

A warning does not change the ring of its own target, because the symbol already has the color of
the warning. With an important or urgent warning, the rings of all targets without such a warning
are muted: they have 40% of their chroma and 45% of their opacity. Thus the warning stands out,
and the pilot can still tell the buddies apart.

## Trails

The trail of a target shows its positions of the last 3 minutes. The map shows the trails of
the 50 targets with a trail that are closest to the ownship. More trails would hide the map
and cause long frames on slow devices. The distance itself has no limit, because the climb of
distant traffic is also useful. A target that becomes one of these 50 targets immediately shows
the complete trail. Without an ownship position, the map shows no traffic trails.

The trail contains direct and WeGlide Live positions and continues when the source changes. A time
of more than 20 seconds between two positions is a gap. WeGlide Live positions normally arrive every
2 to 10 seconds. A longer line would cut across a circle, which takes 20 to 30 seconds.

A [setting](settings.md) turns the trails off or selects their color. By default, the
colors show climb and sink with the color scale of the vario mode of the own trail. The
value is the selected climb estimate at each position, rounded to 0.5 m/s. A part without a
climb estimate is grey. The trails of traffic types without a climb in the label are always
grey. The other selection shows all traffic trails in one dark grey. With an important or
urgent warning, all traffic trails also have this dark grey. The own trail keeps its colors.

While the details of a target are open, the trails of the other targets have 35% of their
normal opacity. The trail of a target with a FLARM warning of any level is not dimmed.

Older parts fade in steps of 15 seconds to 25% opacity. The trail also fades while no report
arrives, so the trail of an old target disappears 3 minutes after its last position.

The trails are two pixels wide, without a halo. They are above the airspaces and below the own
trail. The map updates them once per second, and in a fast [replay](replay.md) up to 10 times per second. After a report, the end of a trail can thus be up
to one second behind its symbol.

The frontend collects the positions. It keeps the positions and the altitudes of the last 10
minutes for the [altitude graph](#altitude-graph). After a restart of the frontend and after a seek
in a replay, this collection starts again.

## Open target on the map

While the details of a target are open, a magenta ring marks the target on the map. A dashed
magenta line goes from the ownship to the target. Its label shows the distance and the true
bearing, such as `12 km  045°`. A distance of 10 or more in the selected unit has no decimal.

The label is in the middle of the line. It is above the target instead when the line is shorter
than 150 pixels, or when the sheet or the edge of the map hides the middle.

The line starts at the received position of the ownship, without
[dead reckoning](flight-view.md#ownship-dead-reckoning). Without an ownship position, the map
shows only the ring. The ring, the line, and the label stay at the last position of a target that
leaves the traffic. The map then no longer shows its symbol.

After a [seek](replay.md#seek) in a replay to a time without the open target, the map shows no ring,
line, and label, because the last position belongs to another time. They come back with the next
report of the target. Until then, the camera also stays in place when the sheet changes.

When the details open, the camera shows the target and the ownship in the map area that the
sheet does not cover. A margin of 64 pixels stays around both, and 124 pixels at the top because
of the menu button. The camera does not zoom in closer than zoom 12, so that both stay in view
for some time. A target farther than 60 km away shows alone in the middle of this area, at zoom
12. This also applies without an ownship position.

After that, the map does not move by itself while the gliders fly, because a moving map can cause
wrong taps. The camera fits the current positions again only when the sheet changes between peek
and half or when the device rotates. At full height in portrait, the camera does not move. The button
for the [whole flight](#whole-flight) also moves the map. After a tap on it, an earlier move of the map
by the user does not count anymore. A move of the map by the user and the end of the details have the
same rules as for the [airspace details](airspace.md#map-and-details).

## Flight track

While the details of a target are open, the map shows its flight track, which contains the positions
of its last flight today. It has the same conditions as the other [data from WeGlide](#data-from-weglide): only for a
target with an address, only while WeGlide Live traffic is on, and never in a [replay](replay.md).
Without a track, for example without a network, the map shows only the [trail](#trails), and there
is no error message. The frontend then asks again each minute. A glider without a takeoff has no
track, because it has only positions on the ground. Without a stored track, the map thus waits for the
first answer about the flight of today.

A track that the [shell](#weglide-requests) still has from an earlier request shows at once when the
details open, also without a network. If it is less than 5 minutes old, there is no request. Otherwise,
a new track replaces it when the response arrives. The stored track does not wait for the answer about
the flight of today, because this can need 10 seconds with a bad network. For a glider on the ground, it
can thus briefly show the positions on the ground.

Without a stored track, the shell loads the track when the details open. The traffic reports of the
target continue each track while the details are open. The frontend uses the server time of the response to
find the time of each position, so a wrong clock of the device does not matter. Only a change of this
clock after the response gives a stored track wrong times, until a new one replaces it.

WeGlide can get positions late, for example after a glider had no mobile network. The frontend thus
loads an open track again when the last answer is 5 minutes old. This check runs each minute. The old
track stays until the new one arrives, and also when the request fails. It goes away when WeGlide has
no positions of today anymore. A reload does not move the map and does not end the view of the
[whole flight](#whole-flight).

WeGlide does not always have the positions that Updraft received by FLARM. After a reload, these
positions stay in the gaps of the new record and after its end.

If a glider flew more than once today, the track and the takeoff in the details normally belong to the
last flight, because WeGlide starts a new record for it. A reload then removes the earlier flight.

The look of the track depends on the zoom. Close up, it has the climb colors. Zoomed out, it is a
[route](#route-of-the-flight). The change is at 0.6 zoom levels above the zoom that shows the whole
flight, but not below zoom 9, because circles are only dots there.

Close up, the track has the climb colors of the trails, and level flight up to 0.3 m/s is grey. Each
line has the average climb of a part in which the altitude stays within 15 m of a steady climb. Thus
circles and gusts do not make stripes. Older parts are paler, mostly in the last hour before the last
load. Climbs keep more of their color than glides, because a pale climb would look like a weak climb.

More than 20 seconds without a position are a gap, as is a change of the altitude source. The change
from the record to the traffic reports also counts as a gap, because the altitudes of direct reports can
differ. Close up, a gap has a grey dotted line, because the flight path or the climb is not known.

The [setting](settings.md) for the trails does not change the track. Close up, the track is grey like
the trails for traffic types without a climb in the label. It is also grey during an important or
urgent warning. It is below the names of the places, the airspaces, and all trails. The marks of the
route are above the names and the airspaces.

### Route of the flight

The route shows where the glider flew, without its circles. It is a magenta line that is darker toward
the glider. Each point is an average over 4 minutes of the flight, so the route cuts a turn point by
1 to 2 km.

Gaps are common, so the route goes straight through a gap of up to 5 minutes. A longer gap has a dotted
line. All traffic types have the same color. During an important or urgent warning, the route and its
marks are grey.

The route has these marks:

- **Takeoff:** a dot with the airfield and the time from [WeGlide](#data-from-weglide), at the start of
  the track. Without a known airfield, it has only the time. It also shows close up. Without a known
  takeoff, there is no dot.
- **Hours:** a circle with the time at each full hour, or at each half hour of a flight of up to 2.5
  hours. There is no circle in a gap with a dotted line, because the position is not known. There is
  also none close to the takeoff or to the glider, or without space for its time.
- **Direction:** an arrow about halfway between two of these marks, but not in a gap or at a sharp turn.

The times are in the time zone of the device. The route follows the live positions, but its marks
change after a reload, and otherwise at most once each minute, so that they do not move with each
report. The hours and the arrows are hidden when the zoom is more than 1.2 levels below the zoom that
shows the whole flight, because they are too close to each other there. The view of the whole flight can
be below this zoom when a distant ownship makes a short flight small. The zoom levels and the places of
the labels are for a map with north at the top.

## Whole flight

While there is a [flight track](#flight-track), a round button on the map changes between the whole
flight and both gliders. The details always open with both gliders. The button is above the sheet, and
in the lower right corner of the map in landscape. It is hidden while the sheet covers the map. A track
that arrives does not move the map.

In the view of the whole flight, the camera shows the flight track, the target, and the ownship in the
map area that the sheet does not cover. A margin of 24 pixels stays around them, and 84 pixels at the
top because of the menu button. A target farther than 60 km away shows without the ownship. The other
rules for the camera are the same as for [both gliders](#open-target-on-the-map).

This view hides the symbols, the labels, the rings, and the trails of the other targets, because they
would cover the flight. It never hides a target with a FLARM warning of any level.

## Inspection and details

The map inspection captures the target IDs that match the selected map point. That
membership stays fixed while the map inspector shows the results or the details.
Later topic updates refresh retained targets with the same ID.

A removed target remains in that result as unavailable. A later update
for the same ID restores it. `/traffic/[id]` opens in the
[map inspector](map-inspector.md#navigation-between-results-and-details). It supports
direct visits and the same live or unavailable behavior. A target that is not in the
traffic when the details open shows "Traffic not found". When a replay ends, the details show
the live target with the same ID, or "Traffic not found". The camera then fits the live target,
or moves back as at the end of the details.

After a [seek](replay.md#seek) in a replay, the last values of a target belong to another time. If
the target is not in the traffic at the new time, the details and the results show only the values
that normally stay the same during a flight: the names, the aircraft type, the note, the frequency,
the receiver, and the ID. They show no age, no altitude, and no direction until the target reports again.

Each traffic row in the map inspection starts with the symbol of the aircraft type,
which shows the direction of flight and the color of a FLARM warning. A
[buddy](#buddies) has a ring in its color around the symbol. The first line has
the competition ID, else the registration, and then the first line of the details header
below. The second line has the other names of this header and the icon of the receiver. A row does
not use the pilot from [WeGlide](#data-from-weglide).
A WeGlide Live target also shows the age of its position there, and a stale or unavailable
target shows it in the caution color. When the position is 60 seconds old, the icon and
the age are on the right instead of the climb and the altitudes.

The altitude relative to the ownship is on the right, above the MSL altitude. Gliders, hang
gliders, paragliders, and unknown traffic show the average climb with the shared climb
averaging method instead. The climb has the same color scale as the map labels. Warnings
do not change the climb colors in the rows. The relative altitude moves below the climb,
or the MSL altitude without an ownship altitude. Stale and unavailable rows are grey, and
show no climb and no warning. Their ring fades with the symbol. A warning does not mute the rings
in the rows.

The header of the traffic details starts with a plate that shows the competition ID as on
the fin of a glider. Without a competition ID, the plate shows the registration, and
without both the symbol of the aircraft type. The first line is the pilot, else the
aircraft model. The second line has the other names, without the registration if the plate
shows it. A target without a pilot shows the pilot from [WeGlide](#data-from-weglide). Without a
pilot and an aircraft model, the first line is the aircraft type, or
"Unknown aircraft" for an unknown type. The second line is then the registration, or the ID
if the plate already shows the registration or there is none. While the details are
scrolled, the header shows only a smaller plate and the first line. While the traffic
loads, and for a target that is not found, the header shows only the ID.

An icon after the names shows the receiver: radio waves for direct reception and a cloud
for WeGlide Live. A WeGlide Live target also shows the age of its position there. A stale or
unavailable target has a crossed-out icon and the age in the caution color.

With a FLARM warning, the plate has the color of the symbol on the map: amber for low, orange
for important, and red for urgent. The header does not name the level, because "Low" next to
the values of a glider can look like a low altitude. Screen readers get the level as text.

Below the header, the traffic details show these parts:

1. The [altitude graph](#altitude-graph).
2. The [flight of today](#data-from-weglide) from WeGlide.
3. The colors of a [buddy](#buddies).
4. The note from the [entered values](#entered-values). It does not show in any other place.
5. The frequency from the [published values](#names).
6. The MSL altitude, the height above ground, the climb, and the ground speed, in the
   selected units.
7. The [link to WeGlide](#data-from-weglide).
8. The "Edit data" row for the [entered values](#entered-values).
9. The receiver, FLARM or WeGlide Live, and the ID.
10. The ["This is me" switch](#own-aircraft).

A value that is not known does not appear. The climb is the average climb with the shared
climb averaging method, as on the map and in the results. Traffic types without a climb on
the map have none in the details either. A stale or unavailable target
has no climb and no ground speed, and keeps its other last values in grey. When the position
is 60 seconds old, their labels are "Last altitude" and "Above ground then".

The height above ground is the MSL altitude minus the terrain elevation below the target. It
is negative for an altitude below the terrain elevation. The frontend asks for the elevation
at most every 10 seconds, so it can belong to an earlier position. It also asks for the last
position of a target without contact. In a replay, the 10 seconds count on its own clock.

The frontend advances the age of a position between two updates, from the time at which the last
update arrived. A replay uses its own clock for this, so the age follows the replay speed and stops
during a pause. The age can then be up to 1 s wrong.

## Data from WeGlide

The traffic details show data from [WeGlide](#weglide-requests) for a target with an address, while
WeGlide Live traffic is on, and never in a [replay](replay.md). The frontend asks for the data when
the details open, and then each minute while they are open. The results do not show this data, and
the map shows only the [flight track](#flight-track) and the takeoff, because Updraft loads the data
only for the open target.

The flight of today has the scored distance, the average speed, and the takeoff time with the
airfield. The time is in the time zone of the device. A glider without a takeoff has no flight. A
distance of zero is hidden with its average speed.

The link opens the live flight on WeGlide, also after the landing. It shows the name and the profile
picture of a known pilot. It does not open the profile of the pilot, because the page of the live
flight has a link to it. A glider without a pilot and without a flight has no link.

Placeholders keep the space of the flight and of the link while the first answer is missing, because a
part that moves under the finger would cause a wrong tap. Without data, or after a failed request,
nothing from WeGlide appears, and there is no error message. The graph then also uses the space of the
flight, so the parts between the graph and the link do not move. Without a graph, this space stays
empty. The parts below a missing link move up once, because an empty space there would look like an
error, and they are not visible at half height. When a later request fails or gives no data, the last
data stays while the details are open. The [flight track](#flight-track) has its own rules for a failed
request and for an answer without positions.

## Altitude graph

The graph in the traffic details shows the altitudes of the last 10 minutes. A shorter history uses a
window of 2 or 5 minutes. A target with fewer than two altitudes in this time has no graph.

The graph shows the received altitudes. Before the first of them, it shows the altitudes of the
[flight track](#flight-track), so that a target that just came into range also has a history. These
altitudes have the same conditions as the other [data from WeGlide](#data-from-weglide). A target
without a received altitude has no graph. With only one received altitude, the graph appears when the
flight track arrives, and the parts below it move down once. Three rules apply:

- The first received altitude is the oldest one that Updraft knows when the details open. The flight
  track does not fill a later gap in the reception.
- The altitudes that the shell omitted from the flight track are on a straight line between the others.
  This changes the climb by less than 0.5 m/s most of the time.
- WeGlide Live sends the same altitudes that WeGlide records, so the line continues without a gap. The
  change to a direct altitude is a change of the altitude source.

The line has the colors of the climbs in the map labels. The climb is the average from 13 seconds
before to 13 seconds after each altitude, so that the color belongs to the slope of the line. If
there is no other altitude in this time, the altitudes beside it give the climb. The colors do not
use the climb averaging method. In the dark theme, the line is lighter. Traffic types without a
climb on the map have a grey line.

More than 20 seconds without an altitude are a gap, as in the [trails](#trails). A change of the
altitude source is also a gap, because it can move the altitude by a step. A gap has a dotted line and
no colored area below it. When two devices with different sources report the same target in turn, each
altitude is a dot between two gaps, and there are no climb colors.

Labels below the line describe the climbs and the glides. A climb has its average climb, and its gain
where there is space. A glide has its loss. The gain and the loss have steps of 10 in the selected
altitude unit. A traffic type without a climb on the map has the same labels, but its sink is a descent
and not a glide.

A climb counts when the altitude gets more than 50 m ahead of a steady climb of 0.3 m/s, and when it
takes at least 20 seconds. It ends when the altitude falls more than 50 m behind this steady climb. A
glide has the same rule with sink. Thus, a short pull-up does not split a glide, and level flight before
or after a climb does not change its average. A climb or glide continues after a gap of up to 60 seconds,
and never after a change of the altitude source. The rule ignores a single altitude when the climb or
sink to it and back is faster than 20 m/s. These limits are a basic heuristic from limited recordings.
Check them again when more debug recordings are available.

A label covers neither the line of the target nor the line of the ownship, and it moves only with
the time axis. It gets another place when a line, another label, or the edge of the graph would touch it,
and when a climb gets the space for its gain. A climb or glide has no label when it is narrower than
0.8 times its label, or when no place below the line is free.

The scale covers at least 200 m, because a smaller range would show the noise of level flight as
climbs. Its lines have round values in the selected altitude unit. The scale stays the same while
the altitudes fit in it and use at least half of it. A range below 200 m counts as 200 m for this.

A thin line shows the altitude of the ownship for comparison. It appears when both aircraft
together need at most 2 times the altitude range of the target, and it is hidden above 2.5 times this
range. Otherwise, the line of the target would be too flat. The two limits prevent that the line
blinks. A range of the target below 150 m counts as 150 m. The frontend collects the altitudes of the
ownship itself, so the graph does not depend on the length of the own trail. This line starts when
Updraft receives the first target. The label "You" is hidden when the last altitude of the ownship is
more than 20 seconds old.

The right edge is the current time. When the last position is 60 seconds old, the graph ends at the
last contact instead, and shows the 10 minutes before it. Its right edge then shows the age, such as
"12 min ago". From an age of 1 hour, the graph shows no other times. A target that leaves the traffic
keeps its graph while the details are open.

## Database refresh

The shell downloads [United FlarmNet](https://turbo87.github.io/united-flarmnet/united.json)
at startup. It loads the saved database before the first download completes.
A successful download schedules the next refresh three hours later. Failed attempts
retry after 1, 5, 15, 30, and then 60 minutes. Further failures retry hourly.
Success resets the retry sequence.

On Android, refresh pauses while the device has no usable network. A refresh that
becomes due during the pause runs when the network returns. When the network
returns or its internet access is confirmed, a failed refresh retries early, but
not less than 1 minute after the last attempt. The retry sequence then starts
again. A running request continues when the network is lost. Desktop platforms do
not report the network state, so refresh does not pause there.

Refresh runs while the application process is alive, including during Android
background operation. Android resume events check for an overdue refresh.
One worker serializes downloads. Closing the process stops refresh.

Requests accept gzip compression to reduce mobile data use. They have a 30-second
timeout and an 8 MiB limit for the decompressed response. The shell validates
the JSON before atomic file replacement and core publication. It rejects empty
files, invalid IDs, and duplicate IDs. HTTP, parsing, and storage failures retain
the previous database and are logged without a user notification. A missing or
unreadable cache leaves traffic usable without database information until refresh
succeeds.

## Excluded behavior

The current contract does not include ADS-B input, radar view, warning
presentation, acknowledgement, or Updraft-calculated collision risk.
