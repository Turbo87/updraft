import type { ComponentProps } from 'svelte';

import { expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';

import { engineRunFixture } from '#lib/engine-run.fixture.js';
import EngineRunDetails from './EngineRunDetails.svelte';

const START = Date.UTC(2026, 6, 4, 12, 32, 5);
const STOP = START + 250_000;
const NEWEST = { unixMilliseconds: START + 600_000, altitudeMslMeters: 1800 };
const ALTITUDES = { startAltitudeMslMeters: 700, stopAltitudeMslMeters: 1100 };

/** Renders the details and returns the text of each value. */
async function values(props: Partial<ComponentProps<typeof EngineRunDetails>>) {
  let run = engineRunFixture(START, STOP, ALTITUDES);
  let defaults = { run, newest: NEWEST, altitudeUnit: 'm' as const };
  let { container } = await render(EngineRunDetails, { ...defaults, ...props });
  return [...container.querySelectorAll('dd')].map((value) => value.textContent);
}

function localTime(unixMilliseconds: number): string {
  return new Intl.DateTimeFormat('en', { timeStyle: 'medium' }).format(unixMilliseconds);
}

it('shows the values between the start and the stop', async () => {
  expect(await values({})).toEqual([localTime(START), localTime(STOP), '4:10 min', '+400 m']);
});

it('shows the values up to the newest sample while the engine runs', async () => {
  let run = engineRunFixture(START, null, { startAltitudeMslMeters: 700 });
  expect(await values({ run })).toEqual([localTime(START), '–', '10:00 min', '+1100 m']);
});

it('shows a lost altitude in the selected unit', async () => {
  let run = engineRunFixture(START, STOP, { ...ALTITUDES, stopAltitudeMslMeters: 600 });
  expect((await values({ run, altitudeUnit: 'ft' }))[3]).toBe('−328 ft');
});

it.each([
  { startAltitudeMslMeters: null, stopAltitudeMslMeters: 1100 },
  { startAltitudeMslMeters: 700, stopAltitudeMslMeters: null },
])('shows no altitude change with a missing altitude: %o', async (altitudes) => {
  let run = engineRunFixture(START, STOP, altitudes);
  expect((await values({ run }))[3]).toBe('–');
});
