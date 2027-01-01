import type { ComponentProps } from 'svelte';

import { beforeEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../app.css';

import { getLocale } from '#lib/paraglide/runtime.js';
import { TapLock } from '#lib/tap-lock.js';
import AreaTargetBar from './AreaTargetBar.svelte';

vi.mock('#lib/paraglide/runtime.js', { spy: true });

let now = 0;

beforeEach(() => {
  now = 0;
  vi.spyOn(performance, 'now').mockImplementation(() => now);
  vi.spyOn(Event.prototype, 'timeStamp', 'get').mockImplementation(() => now);
  return () => vi.restoreAllMocks();
});

function tap(name: string) {
  (page.getByRole('button', { name }).element() as HTMLButtonElement).click();
}

async function renderBar(props: Partial<ComponentProps<typeof AreaTargetBar>> = {}) {
  let calls = { onManualChange: vi.fn(), onPrevious: vi.fn(), onNext: vi.fn() };
  let bar = await render(AreaTargetBar, {
    manual: false,
    tapLock: new TapLock(),
    ...calls,
    ...props,
  });
  return { ...calls, rerender: bar.rerender };
}

it('fixes the target and makes it automatic again', async () => {
  let { onManualChange, rerender } = await renderBar();
  let automatic = page.getByRole('button', { name: 'Automatic' });
  let fixed = page.getByRole('button', { name: 'Fixed' });
  await expect.element(automatic).toHaveAttribute('aria-pressed', 'true');
  tap('Automatic');
  expect(onManualChange).not.toHaveBeenCalled();
  tap('Fixed');
  expect(onManualChange.mock.calls).toEqual([[true]]);

  await rerender({ manual: true });
  await expect.element(fixed).toHaveAttribute('aria-pressed', 'true');
  now += 600;
  tap('Automatic');
  expect(onManualChange.mock.calls).toEqual([[true], [false]]);
});

it('ignores a second tap for 600 ms on each button', async () => {
  let { onManualChange, onPrevious, onNext } = await renderBar();
  tap('Next area');
  now += 599;
  tap('Next area');
  tap('Fixed');
  tap('Previous area');
  expect(onNext).toHaveBeenCalledOnce();
  expect(onManualChange).not.toHaveBeenCalled();
  expect(onPrevious).not.toHaveBeenCalled();
  now += 1;
  tap('Previous area');
  expect(onPrevious).toHaveBeenCalledOnce();
});

it('disables the arrows without another area, and the switch during a seek', async () => {
  await renderBar({ onPrevious: undefined, onNext: undefined, disabled: true });
  for (let name of ['Previous area', 'Automatic', 'Fixed', 'Next area']) {
    await expect.element(page.getByRole('button', { name })).toBeDisabled();
  }
});

it('has space for the German texts beside or above the arrows', async () => {
  vi.mocked(getLocale).mockReturnValue('de');
  await renderBar({ manual: true });
  await document.fonts.load('600 17px Barlow');
  let mode = page.getByRole('group', { name: 'Zielpunkt' }).element();
  // The content of the side panel of a small phone has a width of 308 px, and that of a narrow portrait phone 328 px.
  for (let width of [280, 308, 321, 328, 360]) {
    document.body.style.width = `${width}px`;
    for (let element of [mode, ...mode.children]) {
      expect(element.scrollWidth, `${width}`).toBeLessThanOrEqual(element.clientWidth);
    }
  }
  document.body.style.width = '';
});
