import { vi } from 'vitest';

/** The time between two fake animation frames in milliseconds. */
const FAKE_FRAME_MS = 16;

const realSetTimeout = globalThis.setTimeout;

/** Waits for a real time in milliseconds, also after `useFakeFrames()`. */
export function realDelay(milliseconds = 0): Promise<void> {
  return new Promise((resolve) => realSetTimeout(resolve, milliseconds));
}

/**
 * Advances animation frames, `setTimeout()`, and `performance.now()` only through the test.
 *
 * The fake time continues after the real time and starts at an animation frame.
 *
 * Two real frames first run a frame that the map requested before.
 */
export async function useFakeFrames() {
  await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  let now = performance.now();
  vi.useFakeTimers({
    toFake: [
      'requestAnimationFrame',
      'cancelAnimationFrame',
      'performance',
      'setTimeout',
      'clearTimeout',
    ],
  });
  vi.advanceTimersByTime(Math.ceil(now / FAKE_FRAME_MS) * FAKE_FRAME_MS);
}
