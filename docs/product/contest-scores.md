# Contest scores

Status: Current behavior

Updraft calculates the routes and the points that the current flight gives in
online contests. It also projects the routes that the pilot can still complete. No
screen shows these values yet.

## Contests

Updraft always calculates these scores:

- **WeGlide Free:** the free distance with at most 5 turnpoints, plus a bonus for
  the FAI triangle or the out-and-return.
- **DMSt free flight:** the best one of the free distance with at most 3
  turnpoints, the FAI triangle, the out-and-return, and the straight line.
- **OLC Plus:** the free distance with at most 5 turnpoints, plus a bonus for the
  FAI triangle and a bonus for the OLC Distance. The OLC Distance is the longest line
  from the first fix of the score.
- **WeGlide Speed and DMSt speed:** the longest route with at most 2 turnpoints that
  takes at most 2 hours.
- **Speed-OLC:** the longest route with at most 3 turnpoints that takes at most 2
  hours.

Both kinds of speed route must finish at least as high as they start. Their points are
the distance in kilometers divided by 2.

The [`aeroscore`](https://github.com/glide-rs/aeroscore-rs) crate defines the
rules. The points are for a handicap of 100. They do not use the handicaps of the
active aircraft.

## Flight

The scores use the samples of the [flight recording](flight-recording.md) that have an
altitude. The contests limit the loss of altitude: For most routes, the finish must be
at most 1000 m below the start. Updraft uses the MSL altitude of the samples for this
1000 m rule. A contest server can use the pressure altitude, so it can give a different
result for a route near the limit.

The scores use only the latest flight of the recording. They start at the detected
[release](flight-state.md):

- **During the launch:** the score starts at the newest fix, so it has no routes and no
  points.
- **After the confirmed release:** the score starts at the time of the release. This includes
  the fixes before the confirmation. A provisional release does not count, because it can
  disappear again.
- **Without a known release:** the score starts at the takeoff, so no free flight is lost. A gap
  in the launch can hide the release, or the glider lands before the release is confirmed.
  The distance of the launch then counts.
- **Without a known takeoff:** the score starts at the first fix of the recording, for example
  when the recording starts in the air.

A confirmed takeoff after a landing starts a new flight and removes the scores of the flight
before it. A drive on a road can [count as a takeoff](flight-state.md#limits), so it can also
remove the scores after an outlanding.

The scores do not use the detected [engine runs](flight-state.md). The distance of a flight
with the engine after the release counts. Without a detected engine run, the release of a
self-launch is often too early, so a part of its climb counts too.

## Parts of the flight

A [position jump](#gps-errors) divides the scored flight into parts. No route contains fixes of
two parts. Each score uses the part that gives the most points, so different scores can use
different parts.

The current part is the last one. When the flight has more than one part, the result also has the
start time, the routes, and the points of the current part. The pilot can then see what the present
part gives, although an earlier part is still better. The projections use only the current part.

## Projections

The projections start at the last fix that the scores use. They have distances and
routes, but no points. They can need different ways home, so one flight cannot always
complete all of them. They do not check terrain, airspace, or lift.

The home projection gives the free distance with at most 5 and with at most 3
turnpoints if the pilot flies home now. Home is the position of the latest confirmed
[takeoff](flight-state.md). Until a takeoff is confirmed, home is the position of the
first fix of the recording that has an altitude. This is wrong if the recording starts
in the air, because the takeoff then stays unknown. If the glider takes off during a gap
in the recording, Updraft detects the takeoff after the gap. Home is then a position in
the air.

- The arrival altitude is the terrain elevation at home plus the [arrival
  reserve](settings.md). Without terrain data, the altitude of the fix at home
  replaces the terrain elevation.
- The glide ratio uses the polar, the bugs, the water, the MacCready value, and the
  wind, like the [arrival margins](waypoints.md#arrival-margins).
- If the glider is too low to glide home, the projection assumes that it first flies
  a part of the way without a loss of altitude. The result has the length of this
  part. A route can finish on the way home when the arrival is too low for the 1000 m
  rule.

Without a polar, a current position, or a solution for the glide, there is no home
projection.

The closing projection gives the largest FAI triangle and the best out-and-return that
the pilot can complete with a return to their start. Each one has the distance and the
direction to the start, and the lowest altitude that the 1000 m rule permits there. A
route is missing when the pilot has already completed a better one.

## GPS errors

The scores do not use a fix that is a candidate for a
[position jump](flight-data.md#position-jumps) until the next fixes confirm it. If
the candidate was wrong, the scores never use it. Smaller position errors stay in
the scores. The check does not apply when the fix UTC advances by more than 3 hours, so
the distance across such a gap counts.

A confirmed position jump divides the scored flight into [parts](#parts-of-the-flight). This
does not wait for the answer of the pilot to the question whether a new flight
starts.

## Result

Updraft calculates a new result after each sample. When a calculation takes longer,
the next one includes all samples that arrived in the meantime. The last complete
result stays available during a calculation. Each result has the UTC of the last fix
that it uses.

After a restart, a calculation for a long flight can take some seconds. Until it is
complete, the recording has no result. A new recording also starts without a result.

A [replay](replay.md) has its own scores, which Updraft calculates on a separate thread.

Each result has the best route of each kind, with its distance and its fixes. Each
score refers to the routes that give its points. With more than one part, a score can
use a route that is not the best one of its kind. The result then also has this
route.
