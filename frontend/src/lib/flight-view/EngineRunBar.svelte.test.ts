import { beforeEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import { engineRunFixture } from '#lib/engine-run.fixture.js';
import EngineRunBar from './EngineRunBar.svelte';

let now = 0;

beforeEach(() => {
  now = 0;
  vi.spyOn(performance, 'now').mockImplementation(() => now);
  vi.spyOn(Event.prototype, 'timeStamp', 'get').mockImplementation(() => now);
  return () => vi.restoreAllMocks();
});

const START = new Date(2026, 5, 1, 14, 32, 5).getTime();
const RUNNING = engineRunFixture(START, null);
const STOPPED = engineRunFixture(START, START + 250_000);

function tap(name: string) {
  (page.getByRole('button', { name }).element() as HTMLButtonElement).click();
}

/** Renders the question about `RUNNING` and waits for the tap lock to end. */
async function renderBar() {
  let props = { onConfirm: vi.fn(), onRemove: vi.fn(), onUndo: vi.fn() };
  let prompt = { run: RUNNING, removed: false, since: now };
  let { rerender } = await render(EngineRunBar, { prompt, ...props });
  now += 600;
  let calls = () => Object.values(props).map((it) => it.mock.calls.length);
  return { calls, rerender };
}

it('shows the question with the period of the engine run', async () => {
  let { rerender } = await renderBar();
  let status = page.getByRole('status');
  await expect.element(status).toHaveTextContent('Engine running? since 2:32 PM');
  await rerender({ prompt: { run: STOPPED, removed: false, since: 0 } });
  await expect.element(status).toHaveTextContent('Engine run? 2:32 PM – 2:36 PM');
});

it('confirms and removes the engine run, and undoes the removal', async () => {
  let { calls, rerender } = await renderBar();
  tap('Yes');
  expect(calls()).toEqual([1, 0, 0]);
  now += 600;
  tap('No');
  expect(calls()).toEqual([1, 1, 0]);

  await rerender({ prompt: { run: RUNNING, removed: true, since: now } });
  await expect.element(page.getByRole('status')).toHaveTextContent('Engine run removed');
  now += 600;
  tap('Undo');
  expect(calls()).toEqual([1, 1, 1]);
});

it('ignores taps for 600 ms after a tap and after a new prompt', async () => {
  let { calls, rerender } = await renderBar();
  tap('No');
  now += 599;
  tap('No');
  expect(calls()).toEqual([0, 1, 0]);

  await rerender({ prompt: { run: RUNNING, removed: true, since: now } });
  now += 599;
  tap('Undo');
  expect(calls()).toEqual([0, 1, 0]);
  now += 1;
  tap('Undo');
  expect(calls()).toEqual([0, 1, 1]);
});

it('fills "Yes" from the start of the question', async () => {
  let since = now;
  now = 20_000;
  let props = { onConfirm: vi.fn(), onRemove: vi.fn(), onUndo: vi.fn() };
  let prompt = { run: RUNNING, removed: false, since };
  let { rerender } = await render(EngineRunBar, { prompt, ...props });
  let [fill] = document.getAnimations();
  let { delay, duration } = fill.effect!.getTiming();
  expect([delay, duration]).toEqual([-20_000, 60_000]);

  // A change of the engine run does not move the fill.
  now = 30_000;
  await rerender({ prompt: { ...prompt, run: STOPPED } });
  expect(document.getAnimations()).toEqual([fill]);
  expect(fill.effect!.getTiming().delay).toBe(-20_000);

  await rerender({ prompt: { ...prompt, since: now } });
  let [next] = document.getAnimations();
  expect(next).not.toBe(fill);
  expect(next.effect!.getTiming().delay).toBeCloseTo(0);
});

it('fits beside the Return to position control on a narrow phone', async () => {
  let { rerender } = await renderBar();
  await document.fonts.ready;
  for (let removed of [false, true]) {
    await rerender({ prompt: { run: STOPPED, removed, since: now } });
    let bar = page.getByRole('group', { name: 'Engine run' }).element() as HTMLElement;
    for (let width of [264, 360, 500]) {
      bar.parentElement!.style.width = `${width}px`;
      expect(bar.scrollWidth).toBeLessThanOrEqual(bar.clientWidth);
      for (let button of bar.querySelectorAll('button')) {
        expect(button.scrollWidth).toBeLessThanOrEqual(button.clientWidth);
      }
    }
  }
});
