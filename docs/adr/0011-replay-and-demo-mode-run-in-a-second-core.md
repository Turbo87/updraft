# Replay and demo mode run in a second core

Normal mode always runs, also while the pilot watches a replay or uses demo
mode. It keeps its devices, flight recording, and task progress. The overlay
gets its own core and its own driver, which are of the same types as in normal
mode. The overlay therefore runs the full analysis, and its data cannot mix
with the real flight.

The driver handles I/O through callbacks. In the overlay driver, the callbacks
that open devices, save settings, and write the flight recording do nothing. A
separate player feeds the overlay driver with data from a file or from the demo
simulation, at the time of the [mode clock](0009-each-mode-has-its-own-clock.md).
When the pilot leaves the overlay, the shell discards its core.

## Considered options

- A replay as a device of normal mode needs no second core. The replayed flight
  then mixes with data from real devices and enters the real flight recording.
  Pause, speed, and seek also do not fit a live device.
- One core that switches between normal mode and the overlay uses less memory.
  Normal mode then misses all data while the overlay is shown, which leaves a
  gap in the flight recording and the task progress.
- One driver with two cores avoids a second driver. It must schedule live data
  and replay data together, and a seek must not delay normal mode. This makes
  the driver of normal mode more complex.

## Consequences

- Updraft has normal mode and at most one shown overlay. The design does not
  support more.
- While an overlay is shown, no alert of normal mode reaches the pilot. This
  includes FLARM and airspace warnings. It is a deliberate choice.
- The overlay starts with a copy of the flight settings of normal mode, for
  example MacCready, the active aircraft, and the task. Changes to them stay in
  the overlay. Changes to the lasting setup also apply to normal mode. This
  includes shared settings, for example units, and the stored aircraft with their
  polars. Pilots use an overlay to set up Updraft and must not lose this work.
  Device settings are locked while an overlay is shown.
- A flight-boundary question of normal mode stays hidden until the pilot leaves
  the overlay. After a jump back in time, normal mode can miss fixes until then.
- Two cores need more memory and processing time. A phone is not measured.
