import type { Map, MapMouseEvent, MapTouchEvent } from 'maplibre-gl';
import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';
import type { WaypointFeature } from '#lib/waypoints.js';
import type { SnapProblem } from './snap';

import { areAtSamePlace } from '#lib/navigation-target.js';
import { findHandle } from './map-tap';
import { snapPoint } from './snap';

/** The way of the finger before a tap becomes a drag, in CSS pixels. */
const DRAG_THRESHOLD = 8;
/** The distance of the dragged point above the finger, in CSS pixels. */
const LIFT = 56;
/** The way of the finger after `DRAG_THRESHOLD` in which the point reaches `LIFT`, in CSS pixels. */
const LIFT_WAY = 32;
/** The smallest distance of the lifted point from the top of the map, in CSS pixels. */
const TOP_SPACE = 24;
/** The distance from an edge of the visible map area at which the map moves, in CSS pixels. */
const EDGE = 48;
/** The largest speed of the map at an edge, in CSS pixels for each second. */
const EDGE_SPEED = 260;
/** The longest time of one step of the map, in milliseconds. The browser can skip frames. */
const MAX_STEP_TIME = 50;
/** The longest time from the end of a drag to its click, in milliseconds. */
const CLICK_TIME = 100;
/** The largest distance from the end of a drag to its click, in CSS pixels. */
const CLICK_DISTANCE = 32;

type Place = { x: number; y: number };

/** The finger or the mouse button that holds a circle. */
type Press = {
  pointerId: number;
  /** The points that share the circle, in the order of the task. */
  indexes: number[];
  /** The position of the finger at the start and now, in CSS pixels on the map. */
  start: Place;
  finger: Place;
  /** The largest distance of the finger from its start, in CSS pixels. */
  way: number;
  /** Whether a drag started. It can be canceled already while the finger is still on the screen. */
  dragged: boolean;
};

type Drag = {
  point: TaskPoint;
  previous?: NavigationTarget;
  next?: NavigationTarget;
  otherEnd?: NavigationTarget;
  /** The way from the finger to the point at the start, in CSS pixels. */
  grab: Place;
  /** The place of the point, or `null` when no waypoint is near. */
  held: NavigationTarget | null;
  /** The time of the last frame, in milliseconds. */
  time: number;
  /** Whether the finger or the map moved after the last preview. */
  moved: boolean;
};

export type Drop = {
  /** The ID of the dragged point. */
  id: number;
  /** Whether the point has a new place. */
  changed: boolean;
  /** Tells why the point went back to its old place. */
  problem: SnapProblem | null;
};

type Options = {
  taskEditor: TaskEditor;
  /**
   * The screen area that the sheet covers, in CSS pixels from the bottom and the left edge of the map.
   * No drag starts while it is `null`.
   */
  covered: () => { bottom: number; left: number } | null;
  /** The ID of the point whose details are open. It moves when several points share the circle. */
  selectedId: () => number | null;
  waypoints: () => WaypointFeature[];
  /** Runs when the map moves because the finger is near an edge. */
  onPan: () => void;
  /** Runs after a drop, but not after a canceled drag. */
  onDrop: (drop: Drop) => void;
};

/**
 * Moves a task point with a drag of its circle on the map.
 *
 * The point is above the finger and snaps to a waypoint. `TaskEditor` shows each new place as a
 * preview, and the drop changes the task. A drop without a new place has no effect. A second finger, a
 * change of the screen size, the loss of the window focus, a system gesture, an undo, a rejected
 * command, and a new mode cancel the drag. All other touches go to the map.
 */
export class MapDrag {
  /**
   * The dragged point, or `null` without a drag. `y` is its distance from the top of the map, in CSS
   * pixels. `problem` tells why it has no place now.
   */
  readonly current = $derived.by(() => {
    // A rejected command and a new mode drop the preview. `points` then no longer has an inserted point.
    return this.#options.taskEditor.previewing ? this.#shown : null;
  });
  readonly active = $derived(this.current !== null);
  #shown = $state.raw<{ id: number; y: number; problem: SnapProblem | null } | null>(null);

  #options: Options;
  #map: Map | null = null;
  /** The last pointer that touched the map, until MapLibre reports the same touch. */
  #pointer: PointerEvent | null = null;
  #press: Press | null = null;
  #drag: Drag | null = null;
  #frame = 0;
  /** The last event of a finger or a mouse button that dragged a point. */
  #end: PointerEvent | null = null;

  constructor(options: Options) {
    this.#options = options;
  }

  /** Listens to the map. The returned function cancels the drag and stops this. */
  attach(map: Map): () => void {
    let container = map.getCanvasContainer();
    let markMoved = () => {
      if (this.#drag) this.#drag.moved = true;
    };
    this.#map = map;
    container.addEventListener('pointerdown', this.#rememberPointer);
    map.on('touchstart', this.#start);
    map.on('mousedown', this.#start);
    map.on('move', markMoved);
    return () => {
      this.#release();
      container.removeEventListener('pointerdown', this.#rememberPointer);
      map.off('touchstart', this.#start);
      map.off('mousedown', this.#start);
      map.off('move', markMoved);
      this.#map = null;
    };
  }

  /** Tells whether a click comes from the end of a drag. The browser sends it after a short way. */
  isEndOfDrag({ timeStamp, clientX, clientY }: MouseEvent): boolean {
    if (!this.#end || timeStamp - this.#end.timeStamp >= CLICK_TIME) return false;
    let distance = Math.hypot(clientX - this.#end.clientX, clientY - this.#end.clientY);
    return distance < CLICK_DISTANCE;
  }

  /** Cancels the drag. The point is then at its old place again. */
  cancel = (): void => {
    if (!this.#drag) return;
    this.#endDrag();
    this.#options.taskEditor.cancelPreview();
  };

  #rememberPointer = (event: PointerEvent): void => {
    this.#pointer = event;
  };

  /**
   * Starts a press. This must run in the event of the map, because only this event can keep MapLibre
   * from moving the map with the same finger.
   */
  #start = (event: MapTouchEvent | MapMouseEvent): void => {
    let map = event.target;
    let pointer = this.#pointer;
    // The browser sends a second `mousedown` after a tap.
    this.#pointer = null;
    if (!pointer || pointer.button !== 0 || this.#press || !this.#options.covered()) return;
    let { originalEvent } = event;
    let isPinch = 'targetTouches' in originalEvent && originalEvent.targetTouches.length > 1;
    if (isPinch) return;

    let start = this.#place(map, pointer);
    let position = map.unproject([start.x, start.y]).toArray();
    let handle = findHandle(position, map.getZoom(), this.#options.taskEditor.points);
    if (!handle) return;
    event.preventDefault();
    let { indexes } = handle;
    let { pointerId } = pointer;
    this.#press = { pointerId, indexes, start, finger: start, way: 0, dragged: false };
    window.addEventListener('pointermove', this.#move);
    window.addEventListener('pointerup', this.#lift);
    window.addEventListener('pointercancel', this.#interrupt);
    // Another finger, also on the sheet. The map gets its touch and can zoom at once.
    window.addEventListener('pointerdown', this.#release, { capture: true });
    // Without the focus, the window can miss the end of the touch.
    window.addEventListener('blur', this.#release);
    window.addEventListener('resize', this.cancel);
  };

  /** Cancels the drag and forgets the finger. */
  #release = (): void => {
    this.cancel();
    this.#press = null;
    window.removeEventListener('pointermove', this.#move);
    window.removeEventListener('pointerup', this.#lift);
    window.removeEventListener('pointercancel', this.#interrupt);
    window.removeEventListener('pointerdown', this.#release, { capture: true });
    window.removeEventListener('blur', this.#release);
    window.removeEventListener('resize', this.cancel);
  };

  #interrupt = (event: PointerEvent): void => {
    if (event.pointerId === this.#press?.pointerId) this.#release();
  };

  #move = (event: PointerEvent): void => {
    let press = this.#press;
    if (!press || !this.#map || event.pointerId !== press.pointerId) return;
    press.finger = this.#place(this.#map, event);
    let { start, finger } = press;
    press.way = Math.max(press.way, Math.hypot(finger.x - start.x, finger.y - start.y));
    if (this.#drag) this.#drag.moved = true;
    else if (!press.dragged && press.way > DRAG_THRESHOLD) this.#startDrag(this.#map, press);
  };

  #lift = (event: PointerEvent): void => {
    if (event.pointerId !== this.#press?.pointerId) return;
    this.#move(event);
    if (this.#press.dragged) this.#end = event;
    if (this.#map && this.#drag) this.#drop(this.#map, this.#press, this.#drag);
    this.#release();
  };

  #startDrag(map: Map, press: Press): void {
    press.dragged = true;
    let { taskEditor, selectedId } = this.#options;
    let { points } = taskEditor;
    let { indexes, start } = press;
    let index = indexes.find((index) => points[index]?.id === selectedId()) ?? indexes.at(-1)!;
    let point = points[index];
    // An undo or a rejected command can remove the point after the press.
    if (!point || !('latitudeDegrees' in point.target)) return;

    let ends = [points[0], points.at(-1)];
    let isEnd = points.length >= 3 && ends.includes(point);
    let { x, y } = map.project([point.target.longitudeDegrees, point.target.latitudeDegrees]);
    this.#drag = {
      point,
      previous: points[index - 1]?.target,
      next: points[index + 1]?.target,
      otherEnd: isEnd ? ends.find((end) => end !== point)?.target : undefined,
      grab: { x: x - start.x, y: y - start.y },
      held: point.target,
      time: performance.now(),
      moved: true,
    };
    taskEditor.previewRelocate(point, point.target);
    this.#update(map, press, this.#drag);
    this.#frame = requestAnimationFrame(this.#step);
  }

  #endDrag(): void {
    cancelAnimationFrame(this.#frame);
    this.#drag = null;
    this.#shown = null;
  }

  #step = (now: number): void => {
    let map = this.#map;
    if (!map || !this.#press || !this.#drag) return;
    // An undo, a rejected command, or a new mode drops the preview.
    if (!this.#options.taskEditor.previewing) {
      this.cancel();
      return;
    }
    this.#pan(map, this.#press, Math.min(now - this.#drag.time, MAX_STEP_TIME) / 1000);
    this.#drag.time = now;
    if (this.#drag.moved) this.#update(map, this.#press, this.#drag);
    this.#frame = requestAnimationFrame(this.#step);
  };

  #drop(map: Map, press: Press, drag: Drag): void {
    let { taskEditor, onDrop } = this.#options;
    if (!taskEditor.previewing) return;
    let problem = this.#update(map, press, drag);
    let { point, held } = drag;
    let changed = held !== null && !areAtSamePlace(held, point.target);
    this.#endDrag();
    if (changed) taskEditor.relocate(point, held!);
    else taskEditor.cancelPreview();
    onDrop({ id: point.id, changed, problem });
  }

  /** Moves the map while the finger is near an edge of the visible area, and faster at the edge. */
  #pan(map: Map, { start, finger }: Press, seconds: number): void {
    let covered = this.#options.covered();
    if (!covered) return;
    let { clientWidth, clientHeight } = map.getCanvas();
    let bottom = clientHeight - covered.bottom;
    // Most of a small area must stay free of the edges.
    let edge = Math.min(EDGE, bottom / 6, (clientWidth - covered.left) / 6);
    // A circle can be at an edge already, so the way of the finger counts too. At the top, the
    // point and not the finger is near the edge.
    let right = finger.x - Math.max(clientWidth - edge, start.x + DRAG_THRESHOLD);
    let left = Math.min(covered.left + edge, start.x - DRAG_THRESHOLD) - finger.x;
    let down = finger.y - Math.max(bottom - edge, start.y + DRAG_THRESHOLD);
    let up = Math.min(edge + LIFT, start.y - DRAG_THRESHOLD) - finger.y;
    let pixels = (way: number) =>
      Math.min(1, Math.max(0, way / edge)) * EDGE_SPEED * Math.max(0, seconds);
    let offset: [number, number] = [pixels(right) - pixels(left), pixels(down) - pixels(up)];
    if (offset[0] === 0 && offset[1] === 0) return;
    map.panBy(offset, { animate: false });
    this.#options.onPan();
  }

  /** Shows the point above the finger or at its place. Returns why it has no place, or `null`. */
  #update(map: Map, press: Press, drag: Drag): SnapProblem | null {
    drag.moved = false;
    let { x, y } = pointAbove(press, drag.grab);
    let { lng, lat } = map.unproject([x, y]);
    let options = { ...drag, waypoints: this.#options.waypoints() };
    let snap = snapPoint([lng, lat], map.getZoom(), options);
    let problem = 'problem' in snap ? snap.problem : null;
    let target: NavigationTarget =
      'target' in snap
        ? snap.target
        : { type: 'mapPosition', latitudeDegrees: lat, longitudeDegrees: lng };
    if (problem || target !== drag.held) {
      this.#options.taskEditor.previewRelocate(drag.point, target);
    }
    drag.held = problem ? null : target;
    this.#shown = { id: drag.point.id, y, problem };
    return problem;
  }

  /** Returns the position of a pointer in CSS pixels on the map. */
  #place(map: Map, { clientX, clientY }: PointerEvent): Place {
    let { left, top } = map.getCanvas().getBoundingClientRect();
    return { x: clientX - left, y: clientY - top };
  }
}

/**
 * Returns the position of the dragged point. It moves from its place on the map to its place above the
 * finger while the finger moves. A tap with a small slip thus does not reach another waypoint.
 */
function pointAbove({ finger, way }: Press, grab: Place): Place {
  let progress = Math.min(1, Math.max(0, way - DRAG_THRESHOLD) / LIFT_WAY);
  let x = finger.x + grab.x * (1 - progress);
  let y = finger.y + grab.y * (1 - progress) - LIFT * progress;
  // Near the top of the map, the point must stay visible.
  return { x, y: Math.max(y, Math.min(finger.y, TOP_SPACE)) };
}
