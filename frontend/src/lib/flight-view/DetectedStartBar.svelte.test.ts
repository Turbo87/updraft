import { beforeEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import DetectedStartBar from './DetectedStartBar.svelte';

let now = 0;

beforeEach(() => {
  now = 0;
  vi.spyOn(performance, 'now').mockImplementation(() => now);
  vi.spyOn(Event.prototype, 'timeStamp', 'get').mockImplementation(() => now);
  return () => vi.restoreAllMocks();
});

/** Returns a start at a second after 13:04 in local time. */
function startAt(second: number) {
  return { unixMilliseconds: new Date(2026, 5, 1, 13, 4, second).getTime() };
}

function tap(name: string) {
  (page.getByRole('button', { name }).element() as HTMLButtonElement).click();
}

/** Renders the bar for a start at 13:04:27 and waits for the tap lock to end. */
async function renderBar() {
  let onAccept = vi.fn().mockResolvedValue(true);
  let onIgnore = vi.fn().mockResolvedValue(true);
  let { rerender } = await render(DetectedStartBar, { start: startAt(27), onAccept, onIgnore });
  now += 600;
  return { onAccept, onIgnore, rerender };
}

it('shows the local time of the start with seconds', async () => {
  let { rerender } = await renderBar();
  let status = page.getByRole('status');
  await expect.element(status).toHaveTextContent('Start detected 1:04:27 PM');
  await rerender({ start: startAt(5) });
  await expect.element(status).toHaveTextContent('Start detected 1:04:05 PM');
});

it('accepts and ignores the start', async () => {
  let { onAccept, onIgnore } = await renderBar();
  tap('Accept');
  expect([onAccept, onIgnore].map((it) => it.mock.calls.length)).toEqual([1, 0]);
  now += 600;
  tap('Ignore');
  expect([onAccept, onIgnore].map((it) => it.mock.calls.length)).toEqual([1, 1]);
});

it('ignores taps for 600 ms after a tap and after a new start', async () => {
  let { onAccept, rerender } = await renderBar();
  tap('Accept');
  now += 599;
  tap('Accept');
  expect(onAccept).toHaveBeenCalledTimes(1);

  await rerender({ start: startAt(40) });
  now += 599;
  tap('Accept');
  expect(onAccept).toHaveBeenCalledTimes(1);
  now += 1;
  tap('Accept');
  expect(onAccept).toHaveBeenCalledTimes(2);
});

it('has no effect while it is disabled', async () => {
  let { onAccept, rerender } = await renderBar();
  await rerender({ disabled: true });
  tap('Accept');
  await rerender({ disabled: false });
  expect(onAccept).not.toHaveBeenCalled();
  tap('Accept');
  expect(onAccept).toHaveBeenCalledOnce();
});

it('shows an error until the next tap', async () => {
  let { onAccept } = await renderBar();
  onAccept.mockRejectedValueOnce(new Error('No start detected'));
  tap('Accept');
  let alert = page.getByRole('alert');
  await expect.element(alert).toHaveTextContent('The task change failed or was not saved.');
  now += 600;
  tap('Accept');
  await expect.element(alert).not.toBeInTheDocument();
});

it('fits beside the Return to position control on a narrow phone', async () => {
  let { rerender } = await renderBar();
  let bar = page.getByRole('group', { name: 'Start detected' }).element() as HTMLElement;
  await document.fonts.ready;
  for (let width of [264, 360, 500]) {
    bar.parentElement!.style.width = `${width}px`;
    await rerender({ start: startAt(27) });
    expect(bar.scrollWidth).toBeLessThanOrEqual(bar.clientWidth);
    for (let button of bar.querySelectorAll('button')) {
      expect(button.scrollWidth).toBeLessThanOrEqual(button.clientWidth);
    }
  }
});
