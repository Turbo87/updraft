import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';

import { areAtSamePlace } from '#lib/navigation-target.js';
import { taskLegs, totalDistance } from '#lib/task/legs.js';

/** A point that the task does not have yet. */
export type PreviewedPoint = {
  id: number;
  /** The index in the points with the new one. It counts from 0. */
  index: number;
  /** How much longer the task is with the point, in meters. */
  detourMeters: number;
  /** Whether `showOtherLeg()` has another leg. */
  hasOtherLeg: boolean;
};

/**
 * Shows a new point between two points of the task, until the pilot inserts it.
 *
 * `TaskEditor` has the points with the new one. The preview also ends when the editor drops these
 * points, for example after an undo, a rejected command, or the start of a drag.
 */
export class InsertionPreview {
  #shown = $state.raw<{ points: TaskPoint[]; index: number } | null>(null);

  constructor(private taskEditor: TaskEditor) {}

  /** The new point, or `null` without a preview. */
  get current(): PreviewedPoint | null {
    let { points } = this.taskEditor;
    // Each preview has its own array, also that of a drag.
    if (points !== this.#shown?.points) return null;
    let { index } = this.#shown;
    let point = points[index];
    let others = points.toSpliced(index, 1);
    return {
      id: point.id,
      index,
      detourMeters: detour(others, point, index),
      hasOtherLeg: insertionIndexes(others, point).some((other) => other !== index),
    };
  }

  /**
   * Shows a waypoint in the leg with the smallest detour. Call this only for a task with at least two
   * points and for a waypoint that is not at the place of a point.
   */
  show(target: NavigationTarget): void {
    this.cancel();
    let [index] = insertionIndexes(this.taskEditor.points, { id: -1, target });
    this.#preview(target, index);
  }

  /** Moves the point to another place in the same leg. The place can also be a map position. */
  moveTo(target: NavigationTarget): void {
    let { current } = this;
    if (current) this.#preview(target, current.index);
  }

  /** Shows the point in the leg with the next larger detour. After the last leg, it starts again. */
  showOtherLeg(): void {
    let { current } = this;
    if (!current) return;
    let { points } = this.taskEditor;
    let point = points[current.index];
    let indexes = insertionIndexes(points.toSpliced(current.index, 1), point);
    let next = (indexes.indexOf(current.index) + 1) % indexes.length;
    this.#preview(point.target, indexes[next]);
  }

  /** Changes the task. */
  insert(): void {
    let { current } = this;
    if (!current) return;
    let { target } = this.taskEditor.points[current.index];
    this.taskEditor.insert(target, current.index);
  }

  /** Shows the task without the point again. */
  cancel = (): void => {
    if (this.current) this.taskEditor.cancelPreview();
  };

  #preview(target: NavigationTarget, index: number): void {
    this.taskEditor.previewInsert(target, index);
    this.#shown = { points: this.taskEditor.points, index };
  }
}

/**
 * Returns the indexes that a new point can have between two others, from the smallest to the largest
 * detour. It leaves out the legs from and to the place of the point.
 *
 * When two detours are equal, the later leg is the first one, as for the dots of `legDots()`. In an
 * out-and-return task, a new point thus goes on the way back.
 */
function insertionIndexes(points: TaskPoint[], point: TaskPoint): number[] {
  let differs = (other: TaskPoint) => !areAtSamePlace(other.target, point.target);
  let insertions = points.slice(1).flatMap((next, leg) => {
    let index = leg + 1;
    // Equal detours can have different rounding errors.
    let meters = Math.round(detour(points, point, index));
    return differs(points[leg]) && differs(next) ? [{ index, meters }] : [];
  });
  insertions.sort((a, b) => a.meters - b.meters || b.index - a.index);
  return insertions.map(({ index }) => index);
}

/** Returns how much longer `points` get in meters when the point goes to this index. */
function detour(points: TaskPoint[], point: TaskPoint, index: number): number {
  let [previous, next] = points.slice(index - 1, index + 1);
  let through = totalDistance(taskLegs([previous, point, next]));
  return Math.max(0, through - totalDistance(taskLegs([previous, next])));
}
