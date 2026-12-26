import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../app.css';

import AirspaceIgnoreBar from './AirspaceIgnoreBar.svelte';

let now = 0;

beforeEach(() => {
  now = 0;
  vi.spyOn(performance, 'now').mockImplementation(() => now);
  vi.spyOn(Event.prototype, 'timeStamp', 'get').mockImplementation(() => now);
  return () => vi.restoreAllMocks();
});

function button(name: string) {
  return page.getByRole('button', { name }).element() as HTMLButtonElement;
}

/** Renders the bar for an airspace with active warnings and waits for the tap lock to end. */
async function renderBar() {
  let onIgnore = vi.fn();
  let onUndo = vi.fn();
  let { rerender } = await render(AirspaceIgnoreBar, { locale: 'en', onIgnore, onUndo });
  now += 600;
  return { onIgnore, onUndo, rerender };
}

describe('AirspaceIgnoreBar.svelte', () => {
  it('ignores the warnings for the selected duration', async () => {
    let { onIgnore } = await renderBar();
    for (let name of ['5 min', 'Today', 'Always']) {
      button(name).click();
      now += 600;
    }
    expect(onIgnore.mock.calls).toEqual([['5min'], ['today'], ['always']]);
  });

  it('shows how long the warnings are ignored', async () => {
    let { onUndo, rerender } = await renderBar();
    let status = page.getByRole('status');

    await rerender({ ignored: { duration: '5min', until: new Date(2026, 5, 1, 14, 35) } });
    await expect.element(status).toHaveTextContent('Ignored until 2:35 PM');
    await rerender({ ignored: { duration: 'today' } });
    await expect.element(status).toHaveTextContent('Ignored until tomorrow');
    await rerender({ ignored: { duration: 'always' } });
    await expect.element(status).toHaveTextContent('Always ignored');

    now += 600;
    button('Undo').click();
    expect(onUndo).toHaveBeenCalledOnce();
  });

  it('ignores taps for 600 ms after a tap', async () => {
    let { onIgnore } = await renderBar();
    button('5 min').click();
    now += 599;
    button('Today').click();
    expect(onIgnore.mock.calls).toEqual([['5min']]);
    now += 1;
    button('Today').click();
    expect(onIgnore.mock.calls).toEqual([['5min'], ['today']]);
  });

  it('ignores taps for 600 ms after the state changes', async () => {
    let { onIgnore, onUndo, rerender } = await renderBar();
    await rerender({ ignored: { duration: 'today' } });
    now += 599;
    button('Undo').click();
    expect(onUndo).not.toHaveBeenCalled();
    now += 1;
    button('Undo').click();
    expect(onUndo).toHaveBeenCalledOnce();

    await rerender({ ignored: null });
    now += 599;
    button('5 min').click();
    expect(onIgnore).not.toHaveBeenCalled();
  });

  it('ignores the second tap also when a slow phone handles it late', async () => {
    let { onUndo, rerender } = await renderBar();
    button('Today').click();
    await rerender({ ignored: { duration: 'today' } });
    now += 600;
    // The finger touched the screen before the end of the lock, but the bar handles the tap after it.
    vi.spyOn(Event.prototype, 'timeStamp', 'get').mockImplementation(() => now - 1);
    button('Undo').click();
    expect(onUndo).not.toHaveBeenCalled();
  });

  it('disables all buttons', async () => {
    let { rerender } = await renderBar();
    await rerender({ disabled: true });
    for (let name of ['5 min', 'Today', 'Always']) expect(button(name)).toBeDisabled();
  });
});
