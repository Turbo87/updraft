import type { Map } from 'maplibre-gl';
import type { DraggableMark, DraggedMark } from '#lib/map/mark-drag.js';
import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';
import type { WaypointFeature } from '#lib/waypoints.js';
import type { InsertionPreview } from './insertion-preview.svelte';
import type { Handle } from './map-tap';
import type { SnapProblem } from './snap';

import { closestLongitude } from '#lib/geographic-position.js';
import { MarkDrag } from '#lib/map/mark-drag.js';
import { areAtSamePlace } from '#lib/navigation-target.js';
import { findHandle } from './map-tap';
import { snapPoint } from './snap';

/** What the drag of a circle or of a dot changes. */
type Change = {
  /** The place of the point before the drag, or `null` for a new point. */
  origin: NavigationTarget | null;
  /** Shows the task with the point at a place, without a command. */
  preview: (target: NavigationTarget) => void;
  /** Changes the task, or only the preview of a new point. */
  commit: (target: NavigationTarget) => void;
  /** Shows the task from before the drag again. */
  restore: () => void;
  /** The places of the points before and after the dragged one, and of the other end of the task. */
  previous?: NavigationTarget;
  next?: NavigationTarget;
  otherEnd?: NavigationTarget;
  /** The places of the task that attract the point. */
  others: NavigationTarget[];
};

type Drag = Change & {
  /** The ID of the dragged point. */
  id: number;
  /** The place that attracted the point last, or `null` when it is beside all of them. */
  held: NavigationTarget | null;
  /** The place for a drop now, or `null` when a drop puts the point back. */
  place: NavigationTarget | null;
  /** Why a drop puts the point back, or `null`. */
  problem: SnapProblem | null;
  /** Whether the point reached its full distance above the finger. */
  lifted: boolean;
};

export type Drop = {
  /** The ID of the dragged point. */
  id: number;
  /** Whether the drop changed the task or the preview of a new point. */
  changed: boolean;
  /** Tells why the point has no new place. */
  problem: SnapProblem | null;
};

type Options = {
  taskEditor: TaskEditor;
  /** The new point that the pilot can drag before the insertion. */
  insertion: InsertionPreview;
  /**
   * The screen area that the sheet covers, in CSS pixels from the bottom and the left edge of the map.
   * No drag starts while it is `null`.
   */
  covered: () => { bottom: number; left: number } | null;
  /** The ID of the point whose details are open. It moves when several points share the circle. */
  selectedId: () => number | null;
  /** Whether the map shows the dots of the legs. */
  dots: () => boolean;
  waypoints: () => WaypointFeature[];
  /** Runs when the map moves because the finger is near an edge. */
  onPan: () => void;
  /** Runs after a drop, but not after a canceled drag. */
  onDrop: (drop: Drop) => void;
};

/**
 * Moves a task point with a drag of its circle on the map, or inserts one with a drag of the dot of a
 * leg. A drag of the new point of `InsertionPreview` moves only this preview, and a drag of another circle
 * ends it.
 *
 * `MarkDrag` handles the finger. The point snaps to a waypoint, or becomes a free point beside all of them.
 * `TaskEditor` shows each new place as a preview, and the drop changes the task. A drop at the place of
 * a neighbor has no effect. After a short way, a drop beside all waypoints also has none. An undo, a
 * rejected command, and a new mode also cancel the drag.
 */
export class MapDrag {
  /**
   * The dragged point, or `null` without a drag. `y` is its distance from the top of the map, in CSS
   * pixels. `problem` tells which neighbor is at its place.
   */
  readonly current = $derived.by(() => {
    // A rejected command and a new mode drop the preview. `points` then no longer has an inserted point.
    return this.#options.taskEditor.previewing ? this.#shown : null;
  });
  readonly active = $derived(this.current !== null);
  #shown = $state.raw<{ id: number; y: number; problem: SnapProblem | null } | null>(null);

  #options: Options;
  #gesture: MarkDrag;

  constructor(options: Options) {
    this.#options = options;
    let { covered, onPan } = options;
    this.#gesture = new MarkDrag({ covered, findMark: this.#findMark, onPan });
  }

  /** Listens to the map. The returned function cancels the drag and stops this. */
  attach(map: Map): () => void {
    return this.#gesture.attach(map);
  }

  /** Tells whether a click comes from the end of a drag. */
  isEndOfDrag(event: MouseEvent): boolean {
    return this.#gesture.isEndOfDrag(event);
  }

  /** Cancels the drag. The point is then at its old place again. */
  cancel = (): void => this.#gesture.cancel();

  #findMark = (map: Map, { x, y }: { x: number; y: number }): DraggableMark | null => {
    let { taskEditor, insertion, dots } = this.#options;
    let options = { dots: dots(), markedId: insertion.current?.id ?? null };
    let position = map.unproject([x, y]).toArray();
    let handle = findHandle(position, map.getZoom(), taskEditor.points, options);
    return handle && { position: handle.position, start: () => this.#startDrag(map, handle) };
  };

  #startDrag(map: Map, handle: Handle): DraggedMark | null {
    let { taskEditor } = this.#options;
    let index = 'leg' in handle ? handle.leg + 1 : this.#movedIndex(handle.indexes);
    let change = 'leg' in handle ? this.#insertion(index) : this.#relocation(index);
    // An undo or a rejected command can remove points after the press.
    if (!change) return null;

    // The preview gives an ID to a new point.
    let [longitudeDegrees, latitudeDegrees] = handle.position;
    change.preview({ type: 'mapPosition', latitudeDegrees, longitudeDegrees });
    let { id } = taskEditor.points[index];
    let drag = { ...change, id, held: change.origin, place: null, problem: null, lifted: false };
    return {
      move: (place, lifted) => this.#update(map, drag, place, lifted),
      drop: () => this.#drop(drag),
      cancel: () => {
        this.#shown = null;
        change.restore();
      },
      // An undo, a rejected command, or a new mode drops the preview.
      isValid: () => taskEditor.previewing,
    };
  }

  /**
   * Returns the index of the point that a drag of a shared circle moves. When this is not the new point of
   * the preview, this ends the preview, which can change the index.
   */
  #movedIndex(indexes: number[]): number {
    let { taskEditor, insertion, selectedId } = this.#options;
    let previewed = insertion.current;
    if (previewed && indexes.includes(previewed.index)) return previewed.index;
    let ids = indexes.map((index) => taskEditor.points[index]?.id);
    let id = ids.find((id) => id === selectedId()) ?? ids.at(-1);
    insertion.cancel();
    return taskEditor.points.findIndex((point) => point.id === id);
  }

  #relocation(index: number): Change | null {
    let { taskEditor, insertion } = this.#options;
    let { points } = taskEditor;
    let point = points[index];
    if (!point) return null;
    let last = points.length - 1;
    let otherEnd = index === 0 ? last : index === last ? 0 : null;
    // The map does not show each waypoint of the task, for example below zoom 6. The pilot must also find
    // the old place again. A free point has no old place, so that a small move is possible.
    let isFree = point.target.type === 'mapPosition';
    let others = isFree ? points.toSpliced(index, 1) : points;
    let movePreview = (target: NavigationTarget) => insertion.moveTo(target);
    return {
      origin: point.target,
      ...(insertion.current
        ? { preview: movePreview, commit: movePreview, restore: () => movePreview(point.target) }
        : {
            preview: (target) => taskEditor.previewRelocate(point, target),
            commit: (target) => taskEditor.relocate(point, target),
            restore: () => taskEditor.cancelPreview(),
          }),
      previous: points[index - 1]?.target,
      next: points[index + 1]?.target,
      others: others.map(({ target }) => target),
      // The ends of a task with two points are neighbors.
      ...(points.length >= 3 && otherEnd !== null && { otherEnd: points[otherEnd].target }),
    };
  }

  /** Returns the insertion of a point that gets this index. */
  #insertion(index: number): Change | null {
    let { taskEditor } = this.#options;
    let { points } = taskEditor;
    let [previous, next] = points.slice(index - 1, index + 1);
    if (!next) return null;
    return {
      origin: null,
      preview: (target) => taskEditor.previewInsert(target, index),
      commit: (target) => taskEditor.insert(target, index),
      restore: () => taskEditor.cancelPreview(),
      previous: previous.target,
      next: next.target,
      others: points.map(({ target }) => target),
    };
  }

  #drop({ id, origin, place, problem, commit, restore }: Drag): void {
    this.#shown = null;
    let changed = place !== null && !(origin && areAtSamePlace(place, origin));
    if (changed) commit(place!);
    else restore();
    this.#options.onDrop({ id, changed, problem });
  }

  /**
   * Shows the point at a place above the finger, or at the place that attracts it. `lifted` is the one of
   * `DraggedMark.move()`.
   */
  #update(map: Map, drag: Drag, { x, y }: { x: number; y: number }, lifted: boolean): void {
    if (lifted && !drag.lifted) {
      drag.lifted = true;
      // The old place of a free point attracts it only until then, so that a small move is possible.
      if (drag.held === drag.origin && drag.origin?.type === 'mapPosition') drag.held = null;
    }
    let { lng, lat } = map.unproject([x, y]);
    let options = { ...drag, waypoints: this.#options.waypoints() };
    let snap = snapPoint([lng, lat], map.getZoom(), options);
    let problem = 'problem' in snap ? snap.problem : null;
    let held = 'target' in snap ? snap.target : null;
    // The map can show another copy of the world, but the core accepts only longitudes within ±180°.
    let longitudeDegrees = closestLongitude(lng, 0);
    let target = held ?? { type: 'mapPosition', latitudeDegrees: lat, longitudeDegrees };
    if (target !== drag.held || !this.#shown) drag.preview(target);
    drag.held = held;

    let isFree = problem === 'noWaypoint';
    this.#shown = { id: drag.id, y, problem: isFree ? null : problem };
    if (isFree && drag.lifted) problem = null;
    drag.place = problem ? null : target;
    drag.problem = problem;
  }
}
