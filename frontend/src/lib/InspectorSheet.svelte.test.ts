import { createRawSnippet } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../app.css';

import { withViewport } from '#lib/viewport.fixture.js';
import InspectorSheet from './InspectorSheet.svelte';

const props = {
  label: 'Nearby',
  header: createRawSnippet(() => ({ render: () => '<h2>Header</h2>' })),
  children: createRawSnippet(() => ({ render: () => '<p>Rows</p>' })),
  actions: createRawSnippet(() => ({ render: () => '<button type="button">Act</button>' })),
};

/** Renders the sheet on a 400×800 screen with a 20-pixel top safe area. */
async function renderSheet(
  run: (
    onCameraInset: ReturnType<typeof vi.fn>,
    rendered: Awaited<ReturnType<typeof render<typeof InspectorSheet>>>,
  ) => Promise<void>,
) {
  await withViewport(async (root) => {
    await page.viewport(400, 800);
    root.style.setProperty('--safe-area-top', '20px');
    let onCameraInset = vi.fn();
    let rendered = await render(InspectorSheet, { ...props, size: 'half', onCameraInset });
    await run(onCameraInset, rendered);
  });
}

function sheetHeight(): number {
  return page.getByRole('region', { name: 'Nearby' }).element().getBoundingClientRect().height;
}

function listHeight(): number {
  return page.getByText('Rows').element().parentElement!.getBoundingClientRect().height;
}

describe('InspectorSheet.svelte', () => {
  it('opens at half of the screen and reports the covered map height', async () => {
    await renderSheet(async (onCameraInset) => {
      await expect.poll(() => onCameraInset.mock.lastCall).toEqual([{ bottom: 440 }]);
      await expect.poll(sheetHeight).toBe(440);
    });
  });

  it('cycles the size with the grabber', async () => {
    await renderSheet(async (onCameraInset) => {
      let grabber = page.getByRole('button', { name: 'Resize panel' });

      // Full stops 24 pixels below the top safe area.
      await grabber.click();
      await expect.poll(() => onCameraInset.mock.lastCall).toEqual([{ bottom: 756 }]);
      await expect.poll(sheetHeight).toBe(756);

      // Peek shows the header and the actions but no list.
      await grabber.click();
      let peek = onCameraInset.mock.lastCall![0].bottom;
      await expect.poll(sheetHeight).toBe(peek);
      expect(listHeight()).toBe(0);

      await grabber.click();
      await expect.poll(sheetHeight).toBe(440);
    });
  });

  it('follows a size change from the parent', async () => {
    await renderSheet(async (onCameraInset, { rerender }) => {
      await expect.poll(sheetHeight).toBe(440);

      await rerender({ size: 'full' });
      await expect.poll(() => onCameraInset.mock.lastCall).toEqual([{ bottom: 756 }]);
      await expect.poll(sheetHeight).toBe(756);
    });
  });
});
