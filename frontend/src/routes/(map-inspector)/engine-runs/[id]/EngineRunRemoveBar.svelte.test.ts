import { beforeEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../app.css';

import EngineRunRemoveBar from './EngineRunRemoveBar.svelte';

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

it('removes the engine run and undoes the removal', async () => {
  let onChange = vi.fn();
  let { rerender } = await render(EngineRunRemoveBar, { removed: false, onChange });
  now += 600;
  tap('Remove');
  expect(onChange.mock.calls).toEqual([[true]]);

  await rerender({ removed: true });
  await expect.element(page.getByRole('status')).toHaveTextContent('Engine run removed');
  now += 600;
  tap('Undo');
  expect(onChange.mock.calls).toEqual([[true], [false]]);
});

it('ignores taps for 600 ms after it opens and after each change', async () => {
  let onChange = vi.fn();
  let { rerender } = await render(EngineRunRemoveBar, { removed: false, onChange });
  now += 599;
  tap('Remove');
  expect(onChange).not.toHaveBeenCalled();

  await rerender({ removed: true });
  now += 599;
  tap('Undo');
  expect(onChange).not.toHaveBeenCalled();
});
