import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';

import { flushSync } from 'svelte';

/** The distance from the edge of the visible list at which a drag scrolls it, in CSS pixels. */
const EDGE = 48;
/** The way of the finger towards an edge before the list scrolls, in CSS pixels. */
const EDGE_THRESHOLD = 8;
/** The largest scroll speed, in CSS pixels for each second. */
const SCROLL_SPEED = 400;
/** The longest time of one scroll step, in milliseconds. The browser can skip frames. */
const MAX_STEP_TIME = 50;

type Options = {
  taskEditor: () => TaskEditor;
  /** The positioned list. It has an element with the class `slot` for each point, in their order. */
  list: () => HTMLElement | undefined;
  /** The element that scrolls the list. */
  scroller: () => HTMLElement | undefined;
  /** Runs after a drop, also when the point is at its old place. */
  onDrop: () => void;
};

type Drag = {
  list: HTMLElement;
  scroller: HTMLElement;
  /** The index of the point before the drag. */
  from: number;
  /** The index of the point in the preview. */
  index: number;
  /** The distance from the top of the row to the finger, in CSS pixels. */
  grab: number;
  /** The position of the finger at the start and now, in CSS pixels from the top of the screen. */
  startY: number;
  y: number;
  /** The scroll position at the start, in CSS pixels. */
  scrollTop: number;
  /** The time of the last frame, in milliseconds. */
  time: number;
};

/**
 * Changes the order of the task points with a drag of a handle.
 *
 * The row follows the finger, and `TaskEditor` shows each new order as a preview. The drop changes
 * the task. A second finger, a change of the screen size, the loss of the window focus, a system
 * gesture, an undo, a rejected command, and a new mode cancel the drag. The list then has its old
 * order and its old scroll position again.
 */
export class PointDrag {
  /** The ID of the dragged point, or `null` without a drag. */
  id = $state<number | null>(null);
  /** The distance from the slot of the dragged point down to its row, in CSS pixels. */
  offset = $state(0);

  #options: Options;
  #drag: Drag | null = null;
  /** The pointer that holds the handle. It can hold the handle longer than the drag lasts. */
  #pointerId = 0;
  #frame = 0;

  constructor(options: Options) {
    this.#options = options;
  }

  /**
   * Starts a drag of the point with this index. The handle needs `touch-action: none`, because the
   * browser otherwise scrolls the list and cancels the drag.
   */
  start(event: PointerEvent, index: number): void {
    // The sheet must not change its height with this drag.
    event.stopPropagation();
    let list = this.#options.list();
    let scroller = this.#options.scroller();
    if (event.button !== 0 || this.#drag || !list || !scroller) return;
    let { clientY: y, pointerId } = event;
    let grab = y - slots(list)[index].getBoundingClientRect().top;
    let { scrollTop } = scroller;
    let time = performance.now();
    this.#drag = { list, scroller, from: index, index, grab, startY: y, y, scrollTop, time };
    this.#pointerId = pointerId;

    let taskEditor = this.#options.taskEditor();
    let point = taskEditor.points[index];
    taskEditor.previewMove(point, index);
    this.id = point.id;
    this.#frame = requestAnimationFrame(this.#update);
    // A new order moves the handle in the DOM, which ends a pointer capture. The window gets the
    // events also after that.
    window.addEventListener('pointermove', this.#move);
    window.addEventListener('pointerup', this.#lift);
    window.addEventListener('pointercancel', this.#interrupt);
    window.addEventListener('touchstart', this.#touch, { capture: true, passive: false });
    // Without the focus, the window can miss the end of the touch.
    window.addEventListener('blur', this.destroy);
    window.addEventListener('resize', this.#cancel);
  }

  /** Cancels the drag. Call this when the list leaves the DOM. */
  destroy = (): void => {
    this.#cancel();
    this.#removeListeners();
  };

  #cancel = (): void => {
    if (!this.#drag) return;
    let { scroller, scrollTop } = this.#drag;
    this.#end();
    this.#options.taskEditor().cancelPreview();
    scroller.scrollTop = scrollTop;
  };

  #end(): void {
    cancelAnimationFrame(this.#frame);
    this.#drag = null;
    this.id = null;
    this.offset = 0;
  }

  #removeListeners(): void {
    window.removeEventListener('pointermove', this.#move);
    window.removeEventListener('pointerup', this.#lift);
    window.removeEventListener('pointercancel', this.#interrupt);
    window.removeEventListener('touchstart', this.#touch, { capture: true });
    window.removeEventListener('blur', this.destroy);
    window.removeEventListener('resize', this.#cancel);
  }

  #move = (event: PointerEvent): void => {
    if (this.#drag && event.pointerId === this.#pointerId) this.#drag.y = event.clientY;
  };

  #lift = (event: PointerEvent): void => {
    if (event.pointerId !== this.#pointerId) return;
    this.#move(event);
    this.#removeListeners();
    if (this.#drag) this.#drop(this.#drag);
  };

  #interrupt = (event: PointerEvent): void => {
    if (event.pointerId === this.#pointerId) this.destroy();
  };

  /** Keeps all fingers from the sheet and the map until the finger leaves the handle. */
  #touch = (event: TouchEvent): void => {
    event.stopPropagation();
    if (event.touches.length < 2) return;
    // Another finger must not click.
    event.preventDefault();
    this.#cancel();
  };

  #update = (now: number): void => {
    if (!this.#drag) return;
    // An undo, a rejected command, or a new mode drops the preview.
    if (!this.#options.taskEditor().previewing) {
      this.#cancel();
      return;
    }
    this.#scroll(this.#drag, now);
    this.#place(this.#drag);
    this.#frame = requestAnimationFrame(this.#update);
  };

  #drop(drag: Drag): void {
    let taskEditor = this.#options.taskEditor();
    if (!taskEditor.previewing) {
      this.#cancel();
      return;
    }
    this.#place(drag);
    this.#end();
    if (drag.index === drag.from) taskEditor.cancelPreview();
    else taskEditor.move(taskEditor.points[drag.index], drag.index);
    this.#options.onDrop();
  }

  /** Scrolls the list while the finger is near its top or bottom edge, and faster at the edge. */
  #scroll(drag: Drag, now: number): void {
    let { list, scroller, startY, y } = drag;
    let seconds = Math.min(now - drag.time, MAX_STEP_TIME) / 1000;
    drag.time = now;
    let { top, bottom, height } = scroller.getBoundingClientRect();
    // Most of a low list must stay free of the edges.
    let edge = Math.min(EDGE, height / 6);
    // A handle can be at an edge already, so the way of the finger counts too.
    let up = Math.min(top + edge, startY - EDGE_THRESHOLD) - y;
    let down = y - Math.max(bottom - edge, startY + EDGE_THRESHOLD);
    let speed = (distance: number) => clamp(distance / edge, 0, 1) * SCROLL_SPEED;
    let below = Math.max(0, list.getBoundingClientRect().bottom - bottom);
    scroller.scrollTop += Math.min(speed(down) * seconds, below) - speed(up) * seconds;
  }

  /**
   * Puts the row below the finger, but not outside the visible part of the list. The point changes
   * its index when its row covers the middle of another slot.
   */
  #place(drag: Drag): void {
    let { list, scroller, index, grab, startY, y } = drag;
    let bounds = list.getBoundingClientRect();
    let visible = scroller.getBoundingClientRect();
    let height = slots(list)[index].offsetHeight;
    // An edge can cut the row at the start. Without a move of the finger, the row must stay there.
    let start = startY - grab;
    let highest = Math.max(Math.min(visible.top, start), bounds.top);
    let lowest = Math.min(Math.max(visible.bottom - height, start), bounds.bottom - height);
    let top = clamp(y - grab, highest, lowest) - bounds.top;

    let middles = slots(list).map((slot) => slot.offsetTop + slot.offsetHeight / 2);
    while (top + height > middles[index + 1]) index++;
    while (top < middles[index - 1]) index--;
    if (index !== drag.index) {
      let taskEditor = this.#options.taskEditor();
      taskEditor.previewMove(taskEditor.points[drag.index], index);
      drag.index = index;
      // The slots get their new places.
      flushSync();
    }
    this.offset = top - slots(list)[index].offsetTop;
  }
}

function slots(list: HTMLElement): HTMLElement[] {
  return [...list.querySelectorAll<HTMLElement>('.slot')];
}

/** Limits `value` to a range. The result is `min` when `max` is smaller than `min`. */
function clamp(value: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, value));
}
