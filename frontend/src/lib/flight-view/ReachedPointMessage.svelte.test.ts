import { expect, it, onTestFinished } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { localTime } from '#lib/task/task.fixture.js';
import ReachedPointMessage from './ReachedPointMessage.svelte';

it('announces each reached point', async () => {
  let { rerender } = await render(ReachedPointMessage, { point: null, speedUnit: 'km/h' });
  let region = page.getByRole('status').element();
  expect(region.textContent.trim()).toBe('');

  await rerender({ point: { index: 1, count: 3, time: localTime(14), taskSpeed: null } });
  let message = region.firstElementChild;
  expect(message?.textContent).toBe('Turnpoint 1 reached');

  // The glider reaches the turnpoint again after the pilot selected it.
  await rerender({ point: { index: 1, count: 3, time: localTime(15), taskSpeed: null } });
  expect(region.firstElementChild?.textContent).toBe('Turnpoint 1 reached');
  expect(region.firstElementChild).not.toBe(message);

  await rerender({ point: null });
  expect(region.firstElementChild).toBeNull();
});

it('fits beside the Return to position control with large text on a narrow phone', async () => {
  applyLocaleSetting('de');
  document.documentElement.style.fontSize = '200%';
  onTestFinished(() => {
    applyLocaleSetting(null);
    document.documentElement.style.fontSize = '';
  });
  let time = localTime(14, 20);
  let point = { index: 10, count: 12, time, taskSpeed: 27.2 };
  let { rerender } = await render(ReachedPointMessage, { point, speedUnit: 'km/h' });
  await document.fonts.ready;
  let region = page.getByRole('status').element() as HTMLElement;
  // The width of the map between its left edge and the control, at 360 px.
  region.style.width = '168px';

  function expectFits(expected: string) {
    let message = region.querySelector('span')!;
    let text = document.createRange();
    text.selectNodeContents(message);
    expect(text.toString()).toBe(expected);
    let contentRight = message.getBoundingClientRect().right - 16;
    expect(text.getBoundingClientRect().right).toBeLessThanOrEqual(contentRight);
  }

  expectFits('Wendepunkt 10 erreicht');
  await rerender({ point: { ...point, index: 11 } });
  expectFits('Ziel 14:20 · 98 km/h');
});
