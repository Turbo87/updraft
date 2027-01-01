import type { Position } from 'geojson';
import type { Map, MapMouseEvent, MapTouchEvent } from 'maplibre-gl';

import { closestLongitude } from '#lib/geographic-position.js';

/** The way of the finger before a tap becomes a drag, in CSS pixels. */
const DRAG_THRESHOLD = 8;
/** The distance of the dragged mark above the finger, in CSS pixels. */
const LIFT = 56;
/** The way of the finger after `DRAG_THRESHOLD` in which the mark reaches `LIFT`, in CSS pixels. */
const LIFT_WAY = 32;
/** The smallest distance of the lifted mark from the top of the map, in CSS pixels. */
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

/** A place in CSS pixels from the top left corner of the map. */
type Place = { x: number; y: number };

/** A mark on the map that the pilot can drag. */
export type DraggableMark = {
  position: Position;
  /** Starts a drag of the mark. It returns `null` when the mark does not exist any more. */
  start: () => DraggedMark | null;
};

/** The mark that the finger drags. Either `drop()` or `cancel()` runs at the end. */
export type DraggedMark = {
  /**
   * Shows the mark at a place on the map. `lifted` tells whether the mark reached its full distance above the
   * finger. A shorter way can be a tap that slips.
   */
  move: (place: Place, lifted: boolean) => void;
  /** Puts the mark at the place of the last `move()`. */
  drop: () => void;
  /** Shows the mark at its old place again. */
  cancel: () => void;
  /** Whether the drag can go on. Otherwise, the next frame or the drop cancels it. */
  isValid: () => boolean;
};

/** The finger or the mouse button that holds a mark. */
type Press = {
  pointerId: number;
  mark: DraggableMark;
  /** The position of the finger at the start and now. */
  start: Place;
  finger: Place;
  /**
   * The largest distance of the finger from its start, and the way of the map while the finger was near
   * an edge, in CSS pixels.
   */
  way: number;
  /** Whether a drag started. It can be canceled already while the finger is still on the screen. */
  dragged: boolean;
};

type Drag = {
  mark: DraggedMark;
  /** The way from the finger to the mark at the start, in CSS pixels. */
  grab: Place;
  /** The time of the last frame, in milliseconds. */
  time: number;
  /** Whether the finger or the map moved after the last `DraggedMark.move()`. */
  moved: boolean;
};

type Options = {
  /**
   * The screen area that the sheet covers, in CSS pixels from the bottom and the left edge of the map.
   * No drag starts while it is `null`.
   */
  covered: () => { bottom: number; left: number } | null;
  /** Returns the mark below a finger at this place, or `null` when the touch belongs to the map. */
  findMark: (map: Map, finger: Place) => DraggableMark | null;
  /** Runs when the map moves because the finger is near an edge. */
  onPan?: () => void;
};

/**
 * Lets the pilot drag a mark on the map. The mark is above the finger, and the map moves while the finger is
 * near an edge.
 *
 * A second finger, a change of the screen size, the loss of the window focus, and a system gesture cancel the
 * drag. All touches beside a mark go to the map.
 */
export class MarkDrag {
  #options: Options;
  #map: Map | null = null;
  /** The last pointer that touched the map, until MapLibre reports the same touch. */
  #pointer: PointerEvent | null = null;
  #press: Press | null = null;
  #drag: Drag | null = null;
  #frame = 0;
  /** The last event of a finger or a mouse button that dragged a mark. */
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

  /** Cancels the drag. The mark is then at its old place again. */
  cancel = (): void => {
    this.#endDrag()?.cancel();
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
    let mark = this.#options.findMark(map, start);
    if (!mark) return;
    event.preventDefault();
    let { pointerId } = pointer;
    this.#press = { pointerId, mark, start, finger: start, way: 0, dragged: false };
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
    if (this.#drag?.mark.isValid()) {
      this.#update(this.#press, this.#drag);
      this.#endDrag()?.drop();
    }
    this.#release();
  };

  #startDrag(map: Map, press: Press): void {
    press.dragged = true;
    let { start, mark } = press;
    let [longitude, latitude] = mark.position;
    // A mark near the antimeridian can have the longitude of another copy of the world.
    let { lng } = map.unproject([start.x, start.y]);
    let { x, y } = map.project([closestLongitude(longitude, lng), latitude]);
    let dragged = mark.start();
    if (!dragged) return;

    let grab = { x: x - start.x, y: y - start.y };
    this.#drag = { mark: dragged, grab, time: performance.now(), moved: true };
    this.#update(press, this.#drag);
    this.#frame = requestAnimationFrame(this.#step);
  }

  #endDrag(): DraggedMark | undefined {
    let mark = this.#drag?.mark;
    cancelAnimationFrame(this.#frame);
    this.#drag = null;
    return mark;
  }

  #step = (now: number): void => {
    if (!this.#map || !this.#press || !this.#drag) return;
    if (!this.#drag.mark.isValid()) {
      this.cancel();
      return;
    }
    this.#pan(this.#map, this.#press, Math.min(now - this.#drag.time, MAX_STEP_TIME) / 1000);
    this.#drag.time = now;
    if (this.#drag.moved) this.#update(this.#press, this.#drag);
    this.#frame = requestAnimationFrame(this.#step);
  };

  /** Moves the map while the finger is near an edge of the visible area, and faster at the edge. */
  #pan(map: Map, press: Press, seconds: number): void {
    let { start, finger } = press;
    let covered = this.#options.covered();
    if (!covered) return;
    let { clientWidth, clientHeight } = map.getCanvas();
    let bottom = clientHeight - covered.bottom;
    // Most of a small area must stay free of the edges.
    let edge = Math.min(EDGE, bottom / 6, (clientWidth - covered.left) / 6);
    // A mark can be at an edge already, so the way of the finger counts too. At the top, the
    // mark and not the finger is near the edge.
    let right = finger.x - Math.max(clientWidth - edge, start.x + DRAG_THRESHOLD);
    let left = Math.min(covered.left + edge, start.x - DRAG_THRESHOLD) - finger.x;
    let down = finger.y - Math.max(bottom - edge, start.y + DRAG_THRESHOLD);
    let up = Math.min(edge + LIFT, start.y - DRAG_THRESHOLD) - finger.y;
    let pixels = (way: number) =>
      Math.min(1, Math.max(0, way / edge)) * EDGE_SPEED * Math.max(0, seconds);
    let offset: [number, number] = [pixels(right) - pixels(left), pixels(down) - pixels(up)];
    if (offset[0] === 0 && offset[1] === 0) return;
    map.panBy(offset, { animate: false });
    press.way += Math.hypot(...offset);
    this.#options.onPan?.();
  }

  /** Shows the mark above the finger. */
  #update(press: Press, drag: Drag): void {
    drag.moved = false;
    drag.mark.move(placeAbove(press, drag.grab), press.way >= DRAG_THRESHOLD + LIFT_WAY);
  }

  #place(map: Map, { clientX, clientY }: PointerEvent): Place {
    let { left, top } = map.getCanvas().getBoundingClientRect();
    return { x: clientX - left, y: clientY - top };
  }
}

/**
 * Returns the place of the dragged mark. It moves from its place on the map to its place above the
 * finger while the finger moves. A tap with a small slip thus does not reach another place.
 */
function placeAbove({ finger, way }: Press, grab: Place): Place {
  let progress = Math.min(1, Math.max(0, way - DRAG_THRESHOLD) / LIFT_WAY);
  let x = finger.x + grab.x * (1 - progress);
  let y = finger.y + grab.y * (1 - progress) - LIFT * progress;
  // Near the top of the map, the mark must stay visible.
  return { x, y: Math.max(y, Math.min(finger.y, TOP_SPACE)) };
}
