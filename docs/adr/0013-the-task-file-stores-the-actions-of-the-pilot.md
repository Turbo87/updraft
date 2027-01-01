# The task file stores the actions of the pilot

In flight, the pilot can select the next point of the task and accept a start. The recorded fixes do not show
this. After a restart, Updraft would thus fly to another point than before, and points that the glider reached
after a skipped one would not count.

The task file stores each of these actions with its time, in one list. The next point and the reached points are a
function of the route, the recorded fixes, and the actions of the task. Updraft uses the same function in flight, after an
edit, after a restart, and in a replay. The flight recording contains no action in a task, see
[ADR 0001](0001-recovery-replays-derived-samples.md).

The time of a selection is the UTC of the last recorded fix, and not that of the device clock. The two clocks can
differ, and the fixes in a replay are from another day. With the time of the fix, the order of the fixes and the
selections is always clear.

The time of an accepted start is that of the start, and not that of the tap. A late tap thus gives the same result
as an early one. The entry contains no point: the first point after the start is the next one from this time. When
the pilot goes from the start to another point with a selection, the list gets the accepted start before the
selection.

Only the actions from the current flight recording count. A new recording deletes them in all tasks. After a
restart, Updraft ignores each action that is older than the first fix of the recording, because the file can
still have the actions of an earlier flight.

## Considered options

- User actions in the flight recording have a clear order, and a new recording deletes them. A task that is not
  open must keep its actions too, so each action needs the ID of its task. A copy or the removal of a task then
  also changes the recording.
- Only the next point in the task file is smaller. After an edit, Updraft cannot calculate again which points the
  glider reached, because it does not know when the pilot selected the point.
- An accepted start as a selection of the first point after the start needs no second type of action. After an
  edit, the task would then continue at this point, and not at a point that the pilot inserted before it.
- The stored reached points and the stored next point need no function at startup. They are then a second source
  for the same state, and an edit makes them wrong.

## Consequences

- An edit of the task applies the actions again. A selection contains the ID of its point, so it stays when the
  point moves or gets another place in the order. When an edit removes the point, the selection applies to the
  following one, and an undo brings the point and its selection back.
- A selection without a flight recording has no time. Updraft does not store it, and it ends with the first fix.
- The recording and the task file are two files, so a crash can lose the last fixes before a selection. The
  selection still counts.
- After a seek back in a replay, an accepted start before the new time stays, also when the pilot accepted it later.
- An ignored start is not in the file, because it does not change the progress. After a restart, Updraft can thus
  ask about it again.
- Later actions of the pilot in a task can use the same list.
- The [targets that the pilot moved](../product/tasks.md#manual-targets) are in a list of their own beside the points,
  with the ID of the point. They are no actions, because the pilot can set them before the flight, they stay for later
  flights, and they never change the progress. They are not in the points either: the undo of an edit replaces all
  points, so it would bring old targets back. A target of a removed point stays in the list, so an undo brings it back
  with its point.
