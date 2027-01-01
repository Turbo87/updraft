import type { Page } from '@playwright/test';

/** A place on the screen in CSS pixels. */
type Place = { x: number; y: number };

/** The distance of a mark above the finger that drags it on the map, in CSS pixels. */
export const LIFT = 56;

/** Returns a function that touches the screen with fingers at these places. */
export async function touchscreen(page: Page) {
  let cdp = await page.context().newCDPSession(page);
  return (type: 'touchStart' | 'touchMove' | 'touchEnd', ...fingers: Place[]) =>
    cdp.send('Input.dispatchTouchEvent', {
      type,
      touchPoints: fingers.map((finger, id) => ({ ...finger, id })),
    });
}

/**
 * Runs `action` and waits until the page handled this number of clicks. The browser sends the click of a
 * touch only after the end of the touch.
 *
 * Do not use this for a tap soon after a fast movement of a finger. On Linux, Chromium still scrolls then, and
 * the tap only stops this without a click.
 */
export async function waitForClicks(page: Page, count: number, action: () => Promise<unknown>) {
  let clicks = await page.evaluateHandle((count) => {
    let handled = new Promise<void>((resolve) => {
      let listener = () => {
        if (--count > 0) return;
        window.removeEventListener('click', listener, { capture: true });
        resolve();
      };
      window.addEventListener('click', listener, { capture: true });
    });
    return { handled };
  }, count);
  await action();
  await clicks.evaluate(({ handled }) => handled);
}

/** Touches the screen at this place and lifts the finger at once. */
export async function tap(page: Page, place: Place) {
  let touch = await touchscreen(page);
  await Promise.all([touch('touchStart', place), touch('touchEnd')]);
}

/**
 * Taps twice at the same place and waits until the page handled both taps. In the events, the second tap is
 * always 100 ms after the first one, also on a slow machine. The app gets it only after `delay` milliseconds.
 * A long delay simulates a phone that is too busy to handle the tap at once.
 */
export async function doubleTap(page: Page, place: Place, { delay = 100 } = {}) {
  let cdp = await page.context().newCDPSession(page);
  // The protocol counts the time in seconds since the Unix epoch.
  let start = Date.now() / 1000;
  let tap = (timestamp: number) =>
    Promise.all([
      cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [place], timestamp }),
      cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [], timestamp }),
    ]);
  await waitForClicks(page, 2, async () => {
    await tap(start);
    await page.waitForTimeout(delay);
    await tap(start + 0.1);
  });
}
