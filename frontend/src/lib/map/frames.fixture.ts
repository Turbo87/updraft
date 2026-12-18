import { vi } from 'vitest';

/**
 * Advances animation frames and `performance.now()` only through the test.
 *
 * Two real frames first run a frame that the map requested before.
 */
export async function useFakeFrames() {
  await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  vi.useFakeTimers({ toFake: ['requestAnimationFrame', 'cancelAnimationFrame', 'performance'] });
}
