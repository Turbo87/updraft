import type { Map as MapLibreMap } from 'maplibre-gl';

/**
 * The time between two frames in milliseconds, for 30 frames per second.
 *
 * The map frames are the largest part of the battery use of the flight view. With this limit, the
 * battery current of a Galaxy S23 with a 120 Hz display is about 40% lower.
 */
const FRAME_INTERVAL_MS = 1000 / 30;

/** The time without a limit after the last touch, mouse, or wheel event on the map, in milliseconds. */
const INPUT_HOLD_MS = 1000;

/**
 * The time in milliseconds by which the timer ends before the next frame is due. A timer can end
 * late, and the limiter would then miss the display frame.
 */
const TIMER_LEAD_MS = 6;

/**
 * The time in milliseconds by which a display frame may be too early. Display frames do not come
 * at exact times, and the limiter must not skip a frame because of that.
 */
const FRAME_TOLERANCE_MS = 4;

/** The events that end the limit for `INPUT_HOLD_MS`. */
const INPUT_EVENTS = ['pointerdown', 'pointermove', 'pointerup', 'wheel'];

/**
 * Limits the frame rate of the map while only data and the ownship follower change it.
 *
 * There is no limit for `INPUT_HOLD_MS` after an input on the map, or while a gesture or an animation
 * moves the map. The camera movement of the ownship follower does not count as an animation.
 *
 * The limiter only delays the calls of `requestAnimationFrame()`. The follower and the map still have
 * their own callbacks in the same animation frame, so that Svelte effects run between them.
 */
export class FrameLimiter {
  #isMoved: () => boolean;
  /** The request of the follower that waits for the next frame. */
  #follow: (() => void) | null = null;
  /** The request of the map that waits for the next frame. */
  #repaint: (() => void) | null = null;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #frame: number | undefined;
  /** The time at which the requests last ran, in milliseconds. */
  #lastRun = -Infinity;
  #lastInput = -Infinity;

  /**
   * `isMoved` tells whether a gesture or an animation moves the map. It must return `false` while only
   * the ownship follower moves the map.
   */
  constructor(isMoved: () => boolean) {
    this.#isMoved = isMoved;
  }

  /**
   * Runs the request of the follower when the limit allows the next frame, or immediately without a
   * limit. It replaces a request that still waits.
   */
  schedule(request: () => void): void {
    this.#follow = request;
    this.#schedule();
  }

  /** Limits all frames that `map` requests. The returned function removes the limit. */
  attach(map: MapLibreMap): () => void {
    let container = map.getCanvasContainer();
    let triggerRepaint = map.triggerRepaint.bind(map);
    map.triggerRepaint = () => {
      this.#repaint = triggerRepaint;
      this.#schedule();
    };
    for (let type of INPUT_EVENTS) {
      container.addEventListener(type, this.#handleInput, { capture: true, passive: true });
    }
    return () => {
      map.triggerRepaint = triggerRepaint;
      this.#repaint = null;
      for (let type of INPUT_EVENTS) {
        container.removeEventListener(type, this.#handleInput, { capture: true });
      }
    };
  }

  /** Discards the waiting requests. */
  stop(): void {
    this.#follow = this.#repaint = null;
    this.#cancelWait();
  }

  /** Runs before the listeners of the map, so that the map responds in the next display frame. */
  #handleInput = (): void => {
    this.#lastInput = performance.now();
    this.#run(this.#lastInput);
  };

  #schedule(): void {
    let now = performance.now();
    if (this.#isMoved() || now - this.#lastInput < INPUT_HOLD_MS) this.#run(now);
    else if (this.#timer === undefined && this.#frame === undefined) this.#wait(now);
  }

  #wait(now: number): void {
    let delay = this.#lastRun + FRAME_INTERVAL_MS - TIMER_LEAD_MS - now;
    this.#timer = setTimeout(() => {
      this.#timer = undefined;
      this.#frame = requestAnimationFrame(this.#checkFrame);
    }, delay);
  }

  /**
   * Skips a display frame that is too early. At 60 Hz, one can come between the end of the timer and
   * the time at which the next frame is due.
   */
  #checkFrame = (time: number): void => {
    if (time - this.#lastRun < FRAME_INTERVAL_MS - FRAME_TOLERANCE_MS) {
      this.#frame = requestAnimationFrame(this.#checkFrame);
    } else {
      this.#run(time);
    }
  };

  /**
   * Runs the request of the follower first, so that the map draws the position of the same frame. If
   * the order changed, the ownship would stand still for one frame.
   */
  #run(time: number): void {
    this.#cancelWait();
    let [follow, repaint] = [this.#follow, this.#repaint];
    if (!follow && !repaint) return;
    this.#lastRun = time;
    this.#follow = this.#repaint = null;
    follow?.();
    repaint?.();
  }

  #cancelWait(): void {
    clearTimeout(this.#timer);
    if (this.#frame !== undefined) cancelAnimationFrame(this.#frame);
    this.#timer = this.#frame = undefined;
  }
}
