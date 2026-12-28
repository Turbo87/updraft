# The task file stores the selections of the pilot

In flight, the pilot can select the next point of the task. The recorded fixes do not show this. After a
restart, Updraft would thus fly to another point than before, and points that the glider reached after a skipped
one would not count.

The task file stores each selection with its time. The next point and the reached points are a function of the
route, the recorded fixes, and the selections of the task. Updraft uses the same function in flight, after an
edit, after a restart, and in a replay. The flight recording still contains no user action, as
[ADR 0001](0001-recovery-replays-derived-samples.md) requires.

The time of a selection is the UTC of the last recorded fix, and not that of the device clock. The two clocks can
differ, and the fixes in a replay are from another day. With the time of the fix, the order of the fixes and the
selections is always clear.

Only the selections from the current flight recording count. A new recording deletes them in all tasks. After a
restart, Updraft ignores each selection that is older than the first fix of the recording, because the file can
still have the selections of an earlier flight.

## Considered options

- User actions in the flight recording have a clear order, and a new recording deletes them. A task that is not
  open must keep its selections too, so each action needs the ID of its task. A copy or the removal of a task then
  also changes the recording.
- Only the next point in the task file is smaller. After an edit, Updraft cannot calculate again which points the
  glider reached, because it does not know when the pilot selected the point.
- The stored reached points and the stored next point need no function at startup. They are then a second source
  for the same state, and an edit makes them wrong.

## Consequences

- An edit of the task applies the selections again. A selection contains the ID of its point, so it stays when the
  point moves or gets another place in the order. When an edit removes the point, the selection applies to the
  following one, and an undo brings the point and its selection back.
- A selection without a flight recording has no time. Updraft does not store it, and it ends with the first fix.
- The recording and the task file are two files, so a crash can lose the last fixes before a selection. The
  selection still counts.
- Later actions of the pilot in flight can use the same place and the same time.
