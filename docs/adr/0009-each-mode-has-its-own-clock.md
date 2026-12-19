# Each mode has its own clock

Normal mode takes its time from the device. Each overlay has a mode clock, which
the pilot can pause and which a replay can run faster than real time. The shell
takes both the input timestamps and the UTC ticks of the overlay core from the
mode clock. Averages, filters, stale-data checks, and the 3 h recording rule
then work at every replay speed. The core needs no change, because it receives
time only as an input.

In a replay of an IGC file or a dated NMEA file, the fix times drive the mode
clock. In a replay of a debug recording, the capture times drive it, starting at
the first packet. The UTC of the first dated fix sets the clock at the arrival of
this fix, and the packets before it keep their distance in time. Normal mode also
timed this data by its arrival, so the replay keeps the timing that the pilot saw.

## Considered options

- Device time in the overlay makes the vario wrong, because a replay at 50x
  shortens the time between fixes 50 times. A replay paused for more than 3 h
  would also start a new recording.
- GPS time for a debug recording keeps the clock at the time of the flight, also
  when a simulator pauses. The replay then loses the original timing. Data
  without a GPS time and steps back in time need extra rules.
- Capture time for the analysis and GPS time only for the displayed clock let
  the clock and the scrub bar disagree. The clock can stop or jump during
  playback.

## Consequences

- The overlay clock can differ from the time of the flight when a debug
  recording contains a source whose clock pauses, jumps, or runs at another
  rate, for example a simulator. Solar position uses the GPS time, as in normal
  mode.
- When the device is too slow for the replay speed, the mode clock lags. The
  shell never skips an input, so the result does not depend on the speed.
- [ADR 0005](0005-the-wall-clock-starts-a-new-recording-and-data-jumps-ask-the-pilot.md)
  stays in force for normal mode. In the overlay, the UTC of the mode clock
  replaces the wall clock, and Updraft does not ask the pilot about data jumps.
- Work outside the core that is not part of the flight, for example drawing,
  network timeouts, and reconnection, keeps using the device clocks.
