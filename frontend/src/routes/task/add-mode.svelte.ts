import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';
import type { TapTarget } from './map-tap';

import { waypointTarget } from '#lib/navigation-target.js';
import { isClosed } from '#lib/task/points.js';

type Options = {
  taskEditor: TaskEditor;
  /** Runs after each start, but not for the state at the creation. */
  onStart: () => void;
  onEnd: () => void;
};

/** The longest time between the two taps of a double tap, in milliseconds. */
const DOUBLE_TAP_MS = 500;

/**
 * The mode of the task editor in which each tap on a waypoint on the map adds it to the task.
 *
 * A task with fewer than two points starts in this mode.
 */
export class AddMode {
  active = $state(false);

  #options: Options;
  /** The points at the last call of `follow()`. */
  #points: TaskPoint[];
  /** The last change that `follow()` handled. */
  #followed: TaskEditor['lastChange'];
  /** The finish points of the closed tasks that ended the mode, by ID. The undo starts it again. */
  #endingFinishes: number[] = [];
  /** The point that the last tap added, and the time of this tap. */
  #added = { id: -1, time: -Infinity };

  constructor(options: Options) {
    this.#options = options;
    this.#points = options.taskEditor.points;
    this.#followed = options.taskEditor.lastChange;
    this.active = this.#points.length < 2;
  }

  toggle(): void {
    this.#setActive(!this.active);
  }

  /** Sets the mode for another task, for example after the end of a replay. */
  reset(): void {
    this.#endingFinishes = [];
    this.#setActive(this.#options.taskEditor.points.length < 2);
  }

  /** Closes the task and ends the mode. Call this only as `TaskEditor.close()`. */
  close(): void {
    let { taskEditor } = this.#options;
    taskEditor.close();
    this.#points = taskEditor.points;
    this.#followed = taskEditor.lastChange;
    this.#endClosed();
  }

  /**
   * Starts or ends the mode after a change of the points outside of this class. Call this after each
   * change of the points or of `TaskEditor.lastChange`. A preview has no effect.
   */
  follow(): void {
    let { lastChange, points, closed, previewing } = this.#options.taskEditor;
    if (previewing) return;
    let previous = this.#points;
    this.#points = points;
    if (points.length === 0) this.#setActive(true);
    // After a rejected change, the task of the core can have more than one point again.
    else if (previous.length === 0 && points.length >= 2) this.#setActive(false);

    if (lastChange === this.#followed) return;
    this.#followed = lastChange;
    // A drag of the start or the finish can also close and open the task.
    if (lastChange?.change !== 'close' && lastChange?.change !== 'relocate') return;
    let wasClosed = isClosed(previous);
    if (lastChange.by === 'undo') {
      let undoesEnd = wasClosed && this.#endingFinishes.includes(previous.at(-1)!.id);
      if (undoesEnd && !closed) this.#setActive(true);
    } else if (closed && !wasClosed) this.#endClosed();
  }

  /** Ends the mode because the task is closed now. */
  #endClosed(): void {
    let { id } = this.#options.taskEditor.points.at(-1)!;
    // A drag can open the task and close it again with the same finish.
    this.#endingFinishes = this.#endingFinishes.filter((other) => other !== id);
    if (this.active) this.#endingFinishes.push(id);
    this.#setActive(false);
  }

  /**
   * Handles a tap on the map while the mode is active. `time` is the time of the tap in milliseconds.
   *
   * A tap on the circle of the last point ends the mode, and a tap on the circle of the start closes
   * the task. In a closed task, the last point is the last turnpoint, and a tap on the start ends the
   * mode. All other taps add a point.
   */
  tap(target: TapTarget, time: number): void {
    let { taskEditor } = this.#options;
    let { points, newPointIndex, closed } = taskEditor;
    if ('waypoint' in target) {
      this.#add(waypointTarget(target.waypoint), time);
      return;
    }

    let { indexes } = target;
    let last = newPointIndex - 1;
    if (indexes.includes(last)) {
      let { id, time: addedAt } = this.#added;
      let isSecondTap = points[last].id === id && time - addedAt < DOUBLE_TAP_MS;
      if (!isSecondTap) this.#setActive(false);
    } else if (!indexes.includes(0)) this.#add(points[indexes[0]].target, time);
    else if (closed) this.#setActive(false);
    else this.close();
  }

  #add(target: Parameters<TaskEditor['add']>[0], time: number): void {
    let { taskEditor } = this.#options;
    let index = taskEditor.newPointIndex;
    taskEditor.add(target);
    this.#added = { id: taskEditor.points[index].id, time };
  }

  #setActive(active: boolean): void {
    if (active === this.active) return;
    this.active = active;
    if (active) this.#options.onStart();
    else this.#options.onEnd();
  }
}
