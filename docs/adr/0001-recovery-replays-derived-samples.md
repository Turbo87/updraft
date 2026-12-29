# Recovery replays derived samples

After a crash or an Android process kill, Updraft must rebuild the trail, task
progress, and the flight state. The flight recording stores one derived
sample for each fix of the selected source, and recovery replays these samples.
It stores no raw core inputs and no state snapshots, and the samples contain no
user action. Derived samples are about 10 times smaller than raw inputs and do
not depend on the core version. A rebuilt trail also shows the values that the pilot saw, after
a later polar, ballast, or bugs change.

## Considered options

- Raw core inputs reproduce every derived value and the estimator state
  exactly. Exact replay needs every input with its shell timestamp, which
  includes the 10 Hz UTC ticks, the transport read boundaries, and every
  command. That is about 1.3 MB/h for own-ship data and 2.4 MB/h with FLARM
  traffic. The debug recording does not store core inputs either, see
  [ADR 0010](0010-debug-recordings-store-device-traffic-as-pcapng.md).
- Snapshots are not necessary. A replay of a 5-hour flight with a task takes
  70 ms on an Apple M2 Pro. No phone measurement exists.

## Consequences

- Recovery does not rebuild the estimator state. It seeds the wind filter from
  the wind of the last sample. The circling wind and the 20-second average vario
  fill again in about 60 s and 20 s.
- Task progress is derived from the samples, the active route, and the actions of
  the pilot. The task file stores these actions, see
  [ADR 0013](0013-the-task-file-stores-the-actions-of-the-pilot.md). Takeoff
  and landing are derived from the samples and their terrain elevations.
- Recovery detects the engine runs again from the samples, and also those that the pilot
  removed. The recording therefore has a list with the starts of the removed engine runs. An
  engine run belongs to exactly one recording and to no task, so the list is not in the task
  file. A new recording deletes it together with the samples.
