# Contest scores

Status: Current behavior

Updraft calculates the routes and the points that the current flight gives in
online contests. No screen shows them yet.

## Contests

Updraft always calculates these scores:

- **WeGlide Free:** the free distance with at most 5 turnpoints, plus a bonus for
  the FAI triangle or the out-and-return.
- **DMSt free flight:** the best one of the free distance with at most 3
  turnpoints, the FAI triangle, the out-and-return, and the straight line.
- **OLC Plus:** the free distance with at most 5 turnpoints, plus a bonus for the
  FAI triangle and a bonus for the OLC Distance. The OLC Distance is the longest line
  from the first fix.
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

Updraft does not detect the takeoff, the release, or the engine. The distance of
the tow and of a flight with the engine counts.

## GPS errors

The scores do not use a fix that is a candidate for a
[position jump](flight-data.md#position-jumps) until the next fixes confirm it. If
the candidate was wrong, the scores never use it. Smaller position errors stay in
the scores. The check does not apply when the fix UTC advances by more than 3 hours, so
the distance across such a gap counts.

After a confirmed position jump, the scores use the parts of the flight before and
after the jump separately. Each score uses the part that gives more points. This
does not wait for the answer of the pilot to the question whether a new flight
starts.

## Result

Updraft calculates a new result after each sample. When a calculation takes longer,
the next one includes all samples that arrived in the meantime. The last complete
result stays available during a calculation. Each result has the UTC of the last fix
that it uses.

After a restart, a calculation for a long flight can take some seconds. Until it is
complete, the recording has no result. A new recording also starts without a result.

Each result has the best route of each kind, with its distance and its fixes. Each
score refers to the routes that give its points. After a position jump, a score can
use a route that is not the best one of its kind. The result then also has this
route.
