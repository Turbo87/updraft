import { createRawSnippet } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import '../app.css';

import { withViewport } from '#lib/viewport.fixture.js';
import SheetDialog from './SheetDialog.svelte';

const props = {
  open: true,
  title: 'local.txt',
  description: 'Waypoints',
  children: createRawSnippet(() => ({ render: () => '<p>Content</p>' })),
  onClose: () => {},
};

describe('SheetDialog.svelte', () => {
  it('stays closed until opened', async () => {
    await render(SheetDialog, { ...props, open: false });

    await expect.element(page.getByRole('dialog')).not.toBeInTheDocument();
  });

  it('labels the modal with its title and description', async () => {
    await render(SheetDialog, props);

    let dialog = page.getByRole('dialog', { name: props.title });
    await expect.element(dialog).toBeVisible();
    await expect.element(dialog).toHaveAttribute('aria-modal', 'true');
    await expect.element(dialog).toHaveAccessibleDescription(props.description);
    await expect.element(dialog.getByText('Content')).toBeVisible();
  });

  it('reports a close from the close button, Escape and the scrim', async () => {
    let onClose = vi.fn();
    await render(SheetDialog, { ...props, onClose });

    await page.getByRole('button', { name: 'Close' }).click();
    expect(onClose).toHaveBeenCalledTimes(1);

    await userEvent.keyboard('{Escape}');
    expect(onClose).toHaveBeenCalledTimes(2);

    let scrim = document.querySelector<HTMLElement>('[data-dialog-overlay]');
    await page.elementLocator(scrim!).click({ position: { x: 4, y: 4 } });
    // The outside interaction closes the dialog after a short debounce.
    await expect.poll(() => onClose).toHaveBeenCalledTimes(3);

    await expect.element(page.getByRole('dialog')).toBeInTheDocument();
  });

  it.each([
    // The sheet is 544 pixels wide, so it starts 118 pixels from each side.
    { width: 780, left: 20, right: 20 },
    // The sheet starts 13 pixels from each side, so it covers 19 pixels of the safe area.
    { width: 570, left: 39, right: 20 },
    { width: 500, left: 52, right: 20 },
  ])(
    'pads only the covered part of the left safe area at a width of $width pixels',
    async ({ width, left, right }) => {
      await withViewport(async (root) => {
        await page.viewport(width, 360);
        root.style.setProperty('--safe-area-left', '32px');
        await render(SheetDialog, { ...props, layout: 'adaptive' });

        let style = getComputedStyle(page.getByRole('dialog').element());
        expect([style.paddingLeft, style.paddingRight]).toEqual([`${left}px`, `${right}px`]);
      });
    },
  );
});
