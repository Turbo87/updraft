import type { HTMLAttributes } from 'svelte/elements';
import type { ReplayProfile } from '#lib/client/index.js';

/** How much the graph zooms in for fine positioning. */
const ZOOM = 10;
/** The steps of the arrow keys and of the page keys, in milliseconds. */
const ARROW_STEP = 10_000;
const PAGE_STEP = 300_000;
/** The distance from the edge of the graph that changes the zoom, in CSS pixels. */
const HYSTERESIS = 8;

/** The part of the flight that the graph shows. */
export type TimeWindow = {
  /** Unix milliseconds. */
  start: number;
  /** Milliseconds. */
  span: number;
};

type Options = {
  profile: () => ReplayProfile | null;
  /** The clock of the replay, or the target of a running seek. Keys start from this time. */
  time: () => number;
  /** The space between each side of the graph and the ends of the flight, in CSS pixels. */
  inset: number;
  /** The side of the graph to which the finger slides for fine positioning. */
  zoomSide: () => 'above' | 'below';
  /** Receives the selected time in Unix milliseconds. */
  onSeek: (unixMilliseconds: number) => void;
};

type PointerEventOnGraph = PointerEvent & { currentTarget: HTMLElement };

/**
 * Selects a time on the altitude graph.
 *
 * A drag changes only the preview. The seek starts when the pilot releases the graph, and an
 * interrupted drag does not seek. When the finger leaves the graph on the zoom side, the graph
 * zooms in around its position. The mark stays at the finger, so the time does not jump.
 */
export class Scrubber {
  #options: Options;
  #pointer: number | null = null;
  #preview = $state<number | null>(null);
  #zoom = $state.raw<TimeWindow | null>(null);

  constructor(options: Options) {
    this.#options = options;
  }

  /** The time at the finger during a drag in Unix milliseconds, or `null`. */
  get preview(): number | null {
    return this.#preview;
  }

  get zoomed(): boolean {
    return this.#zoom !== null;
  }

  get window(): TimeWindow {
    let { start, end } = this.#range;
    // A file with only one fix has a length of 0.
    return this.#zoom ?? { start, span: Math.max(end - start, 1) };
  }

  /** The role, the value, and the event handlers of the graph. */
  get attributes(): HTMLAttributes<HTMLDivElement> {
    let { start, end } = this.#range;
    let seconds = (time: number) => Math.round((time - start) / 1000);
    return {
      role: 'slider',
      tabindex: 0,
      'aria-orientation': 'horizontal',
      'aria-valuemin': 0,
      'aria-valuemax': seconds(end),
      'aria-valuenow': seconds(this.#preview ?? this.#options.time()),
      onpointerdown: (event) => this.#down(event),
      onpointermove: (event) => {
        if (event.pointerId === this.#pointer) this.#track(event);
      },
      onpointerup: (event) => this.#up(event),
      onpointercancel: () => this.#reset(),
      onlostpointercapture: () => this.#reset(),
      onkeydown: (event) => this.#key(event),
    };
  }

  get #range(): { start: number; end: number } {
    return this.#options.profile() ?? { start: 0, end: 0 };
  }

  #track(event: PointerEventOnGraph): void {
    let { left, width, top, bottom } = event.currentTarget.getBoundingClientRect();
    let { inset } = this.#options;
    let fraction = (event.clientX - left - inset) / (width - 2 * inset);
    fraction = Math.min(Math.max(fraction, 0), 1);

    let above = this.#options.zoomSide() === 'above';
    let outside = above ? top - event.clientY : event.clientY - bottom;
    if (outside < -HYSTERESIS) this.#zoom = null;
    else if (!this.#zoom && outside > HYSTERESIS) {
      let { start, span } = this.window;
      this.#zoom = { start: start + fraction * (span - span / ZOOM), span: span / ZOOM };
    }
    let { start, span } = this.window;
    this.#preview = Math.round(start + fraction * span);
  }

  #down(event: PointerEventOnGraph): void {
    if (event.button !== 0 || this.#pointer !== null || !this.#options.profile()) return;
    this.#pointer = event.pointerId;
    event.currentTarget.setPointerCapture(event.pointerId);
    this.#track(event);
  }

  #up(event: PointerEventOnGraph): void {
    if (event.pointerId !== this.#pointer) return;
    this.#track(event);
    let time = this.#preview;
    this.#reset();
    if (time !== null) this.#options.onSeek(time);
  }

  #reset(): void {
    this.#pointer = null;
    this.#preview = null;
    this.#zoom = null;
  }

  #key(event: KeyboardEvent): void {
    let { start, end } = this.#range;
    let from = this.#options.time();
    let time = {
      ArrowLeft: from - ARROW_STEP,
      ArrowDown: from - ARROW_STEP,
      ArrowRight: from + ARROW_STEP,
      ArrowUp: from + ARROW_STEP,
      PageDown: from - PAGE_STEP,
      PageUp: from + PAGE_STEP,
      Home: start,
      End: end,
    }[event.key];
    if (time === undefined || !this.#options.profile()) return;
    event.preventDefault();
    this.#options.onSeek(Math.min(Math.max(time, start), end));
  }
}
