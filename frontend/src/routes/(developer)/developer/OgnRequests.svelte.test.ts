import type { OgnStatus } from '#lib/client/index.js';

import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../app.css';

import OgnRequests from './OgnRequests.svelte';

const NOW = Date.UTC(2026, 11, 24, 12);

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date', 'setInterval', 'clearInterval'], now: NOW });
});

afterEach(() => void vi.useRealTimers());

/** Returns each row as its label and its value. */
function rows(): string[][] {
  let rows = page.getByRole('term').elements();
  return rows.map((term) => [term.textContent, term.nextElementSibling!.textContent]);
}

function lastSuccess(secondsAgo: number, reports: number): OgnStatus['lastSuccess'] {
  return { unixMilliseconds: NOW - secondsAgo * 1000, reports };
}

it.each<[OgnStatus['state'], string]>([
  [{ type: 'paused', reason: 'disabled' }, 'Turned off'],
  [{ type: 'paused', reason: 'noNetwork' }, 'No network'],
  [{ type: 'paused', reason: 'noArea' }, 'No known area'],
  [{ type: 'waiting' }, 'Waiting for a response'],
  [{ type: 'working' }, 'Working'],
])('shows %o', async (state, text) => {
  await render(OgnRequests, { status: { state, lastSuccess: null } });

  expect(rows()).toEqual([
    ['State', text],
    ['Last response', '–'],
    ['Reports', '–'],
  ]);
});

it('shows the error and keeps the last response while the requests fail', async () => {
  let error = 'HTTP status server error (503 Service Unavailable)';
  let status: OgnStatus = { state: { type: 'failing', error }, lastSuccess: lastSuccess(130, 0) };
  await render(OgnRequests, { status });

  expect(rows()).toEqual([
    ['State', 'Failing'],
    ['Last response', '2 min'],
    ['Reports', '0'],
    ['Error', error],
  ]);
});

it('advances the age of the last response until the next one', async () => {
  let state = { type: 'working' } as const;
  let view = await render(OgnRequests, { status: { state, lastSuccess: lastSuccess(2, 14) } });
  let age = page.getByRole('definition').nth(1);
  await expect.element(age).toHaveTextContent('2 s');

  vi.advanceTimersByTime(3_500);
  await expect.element(age).toHaveTextContent('5 s');

  // The response arrives between two ticks of the clock.
  let next = { unixMilliseconds: NOW + 3_400, reports: 15 };
  await view.rerender({ status: { state, lastSuccess: next } });
  await expect.element(age).toHaveTextContent('0 s');
});
