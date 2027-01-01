# Flight state

Status: Current behavior

Updraft detects without pilot action when the glider takes off, releases from the launch,
lands, circles, and flies a figure-eight pattern. It also detects the launch method and a running
engine. The `flightState` topic publishes the result. The [trail](settings.md#map-settings), the
[contest scores](contest-scores.md#engine-runs), and the [altitude graph](replay.md#altitude-graph)
of a replay use the engine runs. The [stored tasks](tasks.md#storage) use airborne. The
[start of a task](tasks.md#start) uses airborne, the takeoff, and the release. The [automatic MacCready
mode](automatic-maccready.md) uses the circling, the launch, and the engine runs. No screen shows
the other values yet.

## Published values

The topic is empty without a [flight recording](flight-recording.md). Otherwise it has
these values:

- **Airborne:** whether the glider is in the air, the start time of this value, and its
  status. It is unknown until the samples show it.
- **Takeoff, release, and landing:** the confirmed times of the latest flight.
- **Launch in progress:** whether the launch continues, with the start time of this value and its
  status. The launch starts at the takeoff and ends at the release.
- **Launch method:** winch, aerotow, or self-launch, with its status. It stays after the release
  until the next takeoff.
- **Turn:** straight, circling left, or circling right, with the start time of this value and
  its status. It is unknown until the samples show it.
- **Figure-eight:** the start time of the present figure-eight pattern, or nothing without a
  pattern. The start is the start of the first turn.
- **Engine running:** whether the engine runs, with the start time of this value and its status. It
  is unknown until the engine noise shows an engine run.

All times are fix UTC. The takeoff is the estimated liftoff and not the start of the
ground roll. Updraft publishes times and no running flight time.

A value of airborne is first provisional and then confirmed. A provisional value can
change its time, and it can disappear again. Airborne then returns to the confirmed value
with its original time. A confirmed takeoff, release, or landing is final.

A release is first provisional. When the signs of a release disappear again, the launch
continues. The launch value is unknown on the ground, after a start in the air, and when a gap
hides the takeoff or the release.

The launch method is first a provisional aerotow, or a provisional self-launch during a provisional
engine run. A winch launch is confirmed during its climb. A self-launch is confirmed with its engine
run. An aerotow is confirmed 90 s after the takeoff, or at the confirmed release. A confirmed method
is final, also after a gap. The method does not depend on the engine in the aircraft profile, because
a glider with an engine for self-launch is also often towed.

Circling is provisional from the start of the turn and confirmed after 180 degrees. After a
smaller turn, the turn value returns to the confirmed value with its original time. A course
reversal therefore does not end straight flight, and a short turn to the other side does not end
circling. Straight flight is always confirmed.

The turn value is unknown until airborne is confirmed, and again after a confirmed landing. A
provisional landing keeps it, because the glider can hover. Its start time is never before the
takeoff.

The figure-eight value follows the same conditions. It does not change the turn value, which still
shows circling left or right in the turns of the pattern. A reader that needs only thermals must
check both values.

An engine run is provisional after 10 s of engine noise and confirmed after 30 s. When the noise ends
earlier, the value before it returns. The engine counts as stopped only after a confirmed engine run.
Without one, the value stays unknown, because silence does not show that the engine is off. The value
does not depend on airborne or on the engine in the aircraft profile. When the pilot
[removes](map-inspector.md#engine-run-details) an engine run, the value does not change.

A confirmed takeoff after a landing starts a new flight and removes the release and the
landing. The recording continues. When a recording starts in the air, the takeoff is unknown,
and airborne counts from the first sample.

## Detection

The detection uses the UTC, the position, the altitude, the vertical speed, the terrain
elevation, and the [engine noise level](flight-data.md#engine-noise-level) of the recorded
samples. It derives the ground speed from the positions. It does not use the true airspeed,
because a sensor that repeats an old value would prevent a landing. It uses at most about
one sample each second, so the fix rate of the source has little effect.

**Takeoff:** The glider moves faster than 10 m/s. The takeoff is confirmed after 12 s if the
glider also climbed 10 m or is faster than 20 m/s. With a climb, 5 m/s is sufficient, so a
strong headwind does not hide the takeoff.

**Landing:** The glider stands still, so its position and its height stay the same. A low
ground speed is not sufficient, because a glider can hover in wave. The landing is
provisional after 10 s. It is confirmed after 15 s if the glider slowed down from flying
speed at a constant height, as in a landing roll. Otherwise it is confirmed after 60 s.

**Terrain:** A glider more than 200 m above the terrain has not landed. Terrain data is
optional. Missing terrain data never prevents and never causes a landing.

**Gaps and GPS errors:** After a gap of more than 30 s, the confirmed value stays, and the
detection starts again with new evidence. A GPS receiver can repeat its last position and
altitude in flight. The detection therefore adds up the vertical speed, which comes from the
[pressure altitude](flight-data.md#vertical-speed) when a device supplies it. A climb or a
descent then shows that the glider has not landed. A sudden stop from flying speed also
counts as a GPS error, for at most 5 minutes.

**Launch method:** A climb rate of 10 m/s over 10 s in the first 90 s after the takeoff shows a winch
launch. An engine run that starts at most 5 s after the takeoff shows a self-launch. Each other launch
is an aerotow.

**Release:** A winch launch ends when the climb rate over 5 s falls below 1.5 m/s.

A self-launch ends when the engine noise level stays below 50 for 8 s. The release is the last sample
with a higher level. It is provisional at first, because the pilot can start the engine again. The
launch then continues. The release is confirmed when the climb rate over 10 s is less than half of the
usual climb rate, or after 60 s of silence. A later engine run does not change it.

Some electric engines have a level between 50 and 300 at less power, and a noisy cockpit has the same
level after the engine stop. In this range, and when the level is missing for more than 30 s, the signs
of an aerotow show the release.

No sign alone shows the release of an aerotow. A tow can turn, fly level, or sink, and a glider can
climb directly after the release. The detection therefore adds up the evidence of four signs over
time:

- The climb rate is lower than usual in this launch.
- The ground speed is lower than usual in this launch.
- The glider turns.
- The glider is below the highest point of the launch.

The usual values come from the last 2 minutes of the launch. The release is the moment at which the
evidence starts to grow. It is typically confirmed 20 s later. The weights of the signs come from
recorded aerotows with a known release. The detection starts 50 s after the takeoff, because it
needs the usual values first.

A gap of more than 30 s in the launch hides the release. A gap directly before the takeoff hides the
complete launch, because the glider can fly free already. A position that the GPS receiver repeats
counts as missing.

**Circling:** The detection derives the track and the turn rate from the positions. A filter
of 4 s suppresses gusts. A turn starts above 5 degrees per second. It ends after 8 s below 2
degrees per second, or with a turn to the other side. In a strong wind, a small change of the
heading can reverse the track. The detection therefore counts only as much rotation as a glider
with an airspeed of 20 m/s needs for the same change of the ground velocity.

**Figure-eight:** A pattern has at least three turns to alternating sides. Each turn has 120 to 300
degrees, and the straight parts between them are at most 75 s long. Smaller turns count as part of a
straight part. Long beats along a ridge or in a wave are the same pattern.

A pilot who searches for a thermal also turns to alternating sides, but moves on. The third turn must
therefore be near the first one. The distance between their centers is at most 0.8 times the mean
distance between consecutive turns.

The pattern shows in the third turn. It ends with a turn of more than 300 degrees, with a second turn
to the same side, or 75 s after the last turn.

**Engine:** An engine run starts when the engine noise level stays at 500 or more. Open vents in a
fast glide are also loud, so the glider must also climb, or sink by at most 0.5 m/s on average since
the start of the noise. The engine run ends when the level stays below 300 for 8 s. This needs at
least two samples, so one low value between slow fixes does not end it. The time of the stop is the
last sample with a higher level.

A missing noise level changes nothing for at most 30 s. After a longer time, the value is unknown and
the detection starts again.

**Missing positions:** The turn value is unknown after a gap of more than 30 s. A position that
the GPS receiver repeats counts as missing, so the value stays for at most 30 s. An interval of
more than 15 s between two positions changes nothing, because the glider can fly most of a
circle in it. A gap that makes the turn value unknown also ends a figure-eight pattern.

Live operation, a restart, and a [replay](replay.md) use the same calculation on the same
samples. A restart therefore gives the same state. See
[Recovery replays derived samples](../adr/0001-recovery-replays-derived-samples.md).

## Limits

- In a GPS-only setup, the vertical speed also comes from the GPS. A receiver that repeats its
  last position in flight can then cause a landing, mainly with more than 10 s between fixes.
- After a sudden stop that looks like a GPS error, the landing is confirmed up to about 6
  minutes late, and its time can be about 5 minutes late.
- The landing comes late when the pilot taxis or when helpers push the glider away
  directly after the landing roll.
- A drive on a road counts as a takeoff when it is faster than 20 m/s or climbs 10 m.
- A tow that flies level or sinks for a long time can cause an early release. In a direct release
  into strong lift without a turn, the release comes late.
- A winch launch can show as an aerotow, and its release is then late. This happens with about 10 s
  between fixes, and when the GPS altitude is missing or lags behind the climb.
- The engine noise level often does not show jets and electric engines. Their engine runs then stay
  undetected. After a confirmed engine run, an engine at less power can show as stopped.
- A self-launch without a noise level or with a quiet engine shows as an aerotow, and its release is
  often too early. The same can happen when an electric engine becomes quiet at less power.
- Open vents in level flight or in a climb can show as an engine run. When the noise level comes from the
  microphone, the engine of a tow plane can also show as one.
- An aerotow with such a noise at the takeoff can show as a self-launch, and its release is then too early
  or too late.
- After a fast glide with open vents, an engine run shows late, because the sink since the start of the
  noise still counts.
- Old Cambridge recorders give a level of at most about 195. Their engine runs stay undetected.
- In a wind that is stronger than the airspeed, the track does not rotate, so circles can stay
  undetected.
- A circle that takes longer than 72 s is not detected.
- With more than 15 s between fixes, the turn value stays unknown.
- A figure-eight pattern shows late, typically about 100 s after its start. Its end shows up to 75 s
  late.
- The third turn can become a full circle. The pattern then shows for a short time and disappears.
- A strong wind can move the turns of a figure-eight pattern apart, so the pattern stays undetected.
- With about 10 s between fixes, many figure-eight patterns stay undetected, because a turn then has
  only a few positions.
- The end of circling shows about 13 s late. Its start time includes a correction for the delay.
- A recording that starts in the last seconds before the liftoff can look like a start in
  the air.
