import type { Engine } from '#lib/protocol/generated/Engine.js';

import { expect, it } from 'vitest';

import { aircraftFixture } from '#lib/aircraft.fixture.js';
import { AircraftStore } from './aircraft.svelte';

it.each<[string, Engine | null, boolean]>([
  ['no engine', { type: 'none' }, false],
  ['an engine', { type: 'sustainer', drive: 'jet' }, true],
  ['an unknown engine', null, true],
])('reads from the active aircraft whether it has an engine: %s', (_, engine, hasEngine) => {
  let store = new AircraftStore();
  let value = aircraftFixture();
  let active = value.aircraft.find(({ id }) => id === value.activeAircraftId)!;
  for (let aircraft of value.aircraft) aircraft.engine = { type: 'none' };
  active.engine = engine;

  store.apply({ topic: 'aircraft', value });

  expect(store.hasEngine).toBe(hasEngine);
});
