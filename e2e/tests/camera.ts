import type { Page } from '@playwright/test';

/**
 * Waits until the browser rendered some frames. A new sheet measures itself in the first one, and the
 * next ones have the layout that follows from that.
 */
export async function waitForFrames(page: Page) {
  await page.evaluate(async () => {
    for (let frame = 0; frame < 3; frame++) {
      // The fake clock also replaces `requestAnimationFrame()`. An observer always reports in a real frame.
      await new Promise<void>((resolve) => {
        let observer = new ResizeObserver(() => {
          observer.disconnect();
          resolve();
        });
        observer.observe(document.documentElement);
      });
    }
  });
}

/** Waits until the map has the size of its container and the camera is at its place. */
export async function waitForCamera(page: Page) {
  // The sheet reports its size after the first frame, and the camera moves after that.
  await waitForFrames(page);
  await page.waitForFunction(() => {
    let map = window.__updraftApp?.mapState.map;
    if (!map) return false;
    let { clientWidth, clientHeight } = map.getContainer();
    let canvas = map.getCanvas();
    let isResized = canvas.clientWidth === clientWidth && canvas.clientHeight === clientHeight;
    return isResized && !map.isMoving();
  });
}
