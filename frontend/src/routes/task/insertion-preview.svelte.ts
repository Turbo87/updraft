import type { Position } from 'geojson';
import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';

import { routeCoordinates } from '#lib/map/task-route.js';
import { areAtSamePlace } from '#lib/navigation-target.js';
import { legBetween, shorten } from '#lib/task/legs.js';
import { finishReduction } from '#lib/task/zones.js';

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

  /** `zones` returns the zones of the rule set, which the detour before the finish needs. */
  constructor(
    private taskEditor: TaskEditor,
    private zones: () => RuleSetZones,
  ) {}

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
      detourMeters: detour(others, point, index, this.zones()),
      hasOtherLeg: insertionIndexes(others, point, this.zones()).some((other) => other !== index),
    };
  }

  /**
   * Shows a waypoint in the leg with the smallest detour. Call this only for a task with at least two
   * points and for a waypoint that is not at the place of a point.
   */
  show(target: NavigationTarget): void {
    this.cancel();
    let [index] = insertionIndexes(this.taskEditor.points, { id: -1, target }, this.zones());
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
    let indexes = insertionIndexes(points.toSpliced(current.index, 1), point, this.zones());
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
function insertionIndexes(points: TaskPoint[], point: TaskPoint, zones: RuleSetZones): number[] {
  let differs = (other: TaskPoint) => !areAtSamePlace(other.target, point.target);
  let insertions = points.slice(1).flatMap((next, leg) => {
    let index = leg + 1;
    // Equal detours can have different rounding errors.
    let meters = Math.round(detour(points, point, index, zones));
    return differs(points[leg]) && differs(next) ? [{ index, meters }] : [];
  });
  insertions.sort((a, b) => a.meters - b.meters || b.index - a.index);
  return insertions.map(({ index }) => index);
}

/** Returns how much longer the task gets in meters when the point goes to this index of `points`. */
function detour(points: TaskPoint[], point: TaskPoint, index: number, zones: RuleSetZones): number {
  let [previous, place, next] = routeCoordinates([points[index - 1], point, points[index]]);
  let reduction = index === points.length - 1 ? finishReduction(points, zones) : 0;
  let toNext = (from: Position) => shorten(legBetween(from, next).distanceMeters, reduction);
  let toPlace = legBetween(previous, place).distanceMeters;
  return Math.max(0, toPlace + toNext(place) - toNext(previous));
}
