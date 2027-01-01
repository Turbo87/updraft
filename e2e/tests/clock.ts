import type { Page } from '@playwright/test';

/** Ends the time in which the app ignores taps after a change of the buttons. The page needs the fake clock. */
export async function passTapLock(page: Page) {
  await page.clock.fastForward(600);
}

/**
 * Runs `action` while the clock of the page stands still. Its taps thus follow each other at once, also on
 * a slow machine, and no animation of the map goes on. The clock jumps forward first, which also ends the
 * time in which the app ignores taps. The page needs the fake clock.
 */
export async function withPausedClock(page: Page, action: () => Promise<unknown>) {
  // The clock cannot go back, and it runs on until the page gets the command.
  await page.clock.pauseAt(await page.evaluate(() => Date.now() + 10_000));
  await action();
  await page.clock.resume();
}
