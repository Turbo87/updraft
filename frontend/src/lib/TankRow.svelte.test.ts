import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import TankRow from './TankRow.svelte';

const increase = page.getByRole('button', { name: 'Increase Wing by 1 L' });

async function renderRow(liters: number) {
  let setLiters = vi.fn().mockResolvedValue(undefined);
  let tank = { name: 'Wing', capacityLiters: 190, liters };
  let view = await render(TankRow, { tank, unit: 'L', setLiters });
  return { ...view, setLiters };
}

function point(type: string, button = 0): void {
  increase.element().dispatchEvent(new PointerEvent(type, { bubbles: true, button }));
}

/** Ends a press like a browser, which sends a click after the release on a button. */
function release(): void {
  point('pointerup');
  increase.element().dispatchEvent(new MouseEvent('click', { bubbles: true, detail: 1 }));
}

describe('TankRow.svelte', () => {
  beforeEach(() => void vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] }));
  afterEach(() => void vi.useRealTimers());

  it('changes the amount by one step after a tap', async () => {
    let { setLiters } = await renderRow(100);
    point('pointerdown');
    await vi.advanceTimersByTimeAsync(400);
    release();
    await vi.advanceTimersByTimeAsync(5000);
    expect(setLiters.mock.calls).toEqual([[101]]);
  });

  it('keeps changing the amount, and then faster, while the pilot holds a button', async () => {
    let { setLiters } = await renderRow(100);
    point('pointerdown');
    await vi.advanceTimersByTimeAsync(499);
    expect(setLiters).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);
    expect(setLiters).toHaveBeenLastCalledWith(101);
    await vi.advanceTimersByTimeAsync(1000);
    let first = setLiters.mock.lastCall![0] - 101;
    await vi.advanceTimersByTimeAsync(1000);
    await vi.advanceTimersByTimeAsync(1000);
    let last = setLiters.mock.lastCall![0];
    expect(last - 101 - first).toBeGreaterThan(3 * first);

    release();
    await vi.advanceTimersByTimeAsync(5000);
    expect(setLiters).toHaveBeenLastCalledWith(last);
  });

  it('stops at a full tank', async () => {
    let { setLiters } = await renderRow(188);
    point('pointerdown');
    await vi.advanceTimersByTimeAsync(5000);
    expect(setLiters.mock.calls).toEqual([[189], [190]]);
    await expect.element(increase).toBeDisabled();
  });

  it.each(['pointercancel', 'pointerleave'])('stops after "%s"', async (type) => {
    let { setLiters } = await renderRow(100);
    point('pointerdown');
    await vi.advanceTimersByTimeAsync(500);
    point(type);
    await vi.advanceTimersByTimeAsync(5000);
    expect(setLiters.mock.calls).toEqual([[101]]);
  });

  it('stops when the row disappears', async () => {
    let { setLiters, unmount } = await renderRow(100);
    point('pointerdown');
    await vi.advanceTimersByTimeAsync(500);
    await unmount();
    await vi.advanceTimersByTimeAsync(5000);
    expect(setLiters.mock.calls).toEqual([[101]]);
  });

  it('ignores other mouse buttons', async () => {
    let { setLiters } = await renderRow(100);
    point('pointerdown', 2);
    await vi.advanceTimersByTimeAsync(5000);
    expect(setLiters).not.toHaveBeenCalled();
  });

  it('works with the keyboard after a hold', async () => {
    let { setLiters } = await renderRow(100);
    point('pointerdown');
    await vi.advanceTimersByTimeAsync(500);
    point('pointerleave');
    (increase.element() as HTMLElement).focus();
    await userEvent.keyboard('{Enter}');
    expect(setLiters.mock.calls).toEqual([[101], [102]]);
  });
});
