import type { ComponentProps } from 'svelte';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { FakeClient } from '#lib/client/fake.js';
import { metricUnits } from '#lib/settings.fixture.js';
import { TrafficStore } from '#lib/stores/traffic.svelte.js';
import { trafficTarget } from '#lib/traffic.fixture.js';
import TrafficDetails from './TrafficDetails.svelte';

const target = trafficTarget('ABC123', {
  identity: { frequency: '123.450' },
  altitudeMslMeters: 1180,
  climb: { average20s: 2, average30s: 0, normalizedEma: -1, smoothed20s: 1 },
});

function createStore(...targets: PublishedTrafficTarget[]): TrafficStore {
  let traffic = new TrafficStore();
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: targets } });
  return traffic;
}

function createClient(terrainElevationMeters: number | null): FakeClient {
  let client = new FakeClient();
  client.setPositionInspection({ terrainElevationMeters, glide: null });
  return client;
}

function renderDetails(props: Partial<ComponentProps<typeof TrafficDetails>> = {}) {
  return render(TrafficDetails, {
    id: target.id,
    client: createClient(270),
    traffic: createStore(target),
    units: metricUnits,
    climbAverageMethod: 'average20s',
    ...props,
  });
}

/** Returns the label and the value of each row and cell. */
function readValues(): Record<string, string> {
  let labels = [...document.querySelectorAll('dt')];
  let text = (element: Element) => element.textContent.trim().replace(/\s+/g, ' ');
  return Object.fromEntries(labels.map((dt) => [text(dt), text(dt.nextElementSibling!)]));
}

it('shows the frequency, the values, the receiver, and the ID', async () => {
  await renderDetails();

  await expect.poll(readValues).toEqual({
    Frequency: '123.450 MHz',
    Altitude: '1180 m MSL',
    'Above ground': '910 m',
    Climb: '+2.0 m/s',
    'Received by': 'FLARM',
    ID: 'ABC123',
  });
});

it('shows no cell for an unknown value', async () => {
  let id = 'random:ABC123';
  let unknown = trafficTarget(id, { source: 'ogn', altitudeMslMeters: null });
  await renderDetails({ id, traffic: createStore(unknown) });

  expect(readValues()).toEqual({ 'Received by': 'OGN', ID: 'RANDOM ABC123' });
});

it('shows no height above ground without terrain data', async () => {
  await renderDetails({ client: createClient(null) });

  expect(readValues()).toMatchObject({ Altitude: '1180 m MSL' });
  expect(readValues()).not.toHaveProperty('Above ground');
});

it('shows a negative height below the terrain', async () => {
  await renderDetails({ client: createClient(1200) });

  await expect.poll(readValues).toMatchObject({ 'Above ground': '−20 m' });
});

it('shows the climb with the selected method and unit', async () => {
  let { rerender } = await renderDetails({ climbAverageMethod: 'normalizedEma' });
  expect(readValues().Climb).toBe('−1.0 m/s');

  await rerender({ units: { ...metricUnits, verticalSpeed: 'ft/min', altitude: 'ft' } });
  expect(readValues()).toMatchObject({ Altitude: '3871 ft MSL', Climb: '−197 ft/min' });
});

it('updates the values and hides the climb of a stale target', async () => {
  let traffic = createStore(target);
  await renderDetails({ traffic });

  let upserts = [{ ...target, altitudeMslMeters: 1200, stale: true }];
  traffic.apply({ topic: 'traffic', value: { type: 'delta', value: { upserts, removed: [] } } });

  await expect.poll(readValues).toMatchObject({
    Altitude: '1200 m MSL',
    'Above ground': '930 m',
  });
  expect(readValues()).not.toHaveProperty('Climb');
});

it('keeps the last values of a target that leaves the traffic', async () => {
  vi.useFakeTimers({ toFake: ['performance', 'setInterval', 'clearInterval'] });
  try {
    let traffic = createStore(target);
    await renderDetails({ traffic });

    let value = { upserts: [], removed: [target.id] };
    traffic.apply({ topic: 'traffic', value: { type: 'delta', value } });
    await expect.poll(readValues).not.toHaveProperty('Climb');
    expect(readValues()).toMatchObject({ Altitude: '1180 m MSL' });

    vi.advanceTimersByTime(60_000);
    await expect.poll(readValues).toEqual({
      Frequency: '123.450 MHz',
      'Last altitude': '1180 m MSL',
      'Above ground then': '910 m',
      'Received by': 'FLARM',
      ID: 'ABC123',
    });
  } finally {
    vi.useRealTimers();
  }
});

it('shows no values without a target', async () => {
  await renderDetails({ traffic: createStore() });

  await expect.element(page.getByText('Traffic not found.')).toBeVisible();
  expect(readValues()).toEqual({});
});

it('marks the own aircraft with a switch and takes the mark back', async () => {
  let onChange = vi.fn().mockResolvedValue(undefined);
  let { rerender } = await renderDetails({ ownAircraft: { marked: false, onChange } });
  let control = page.getByRole('switch', { name: 'This is me' });
  await expect.element(control).not.toBeChecked();
  await expect.element(page.getByText('Do not show my own aircraft as traffic')).toBeVisible();

  await control.click();
  expect(onChange).toHaveBeenLastCalledWith(true);
  await rerender({ ownAircraft: { marked: true, onChange } });
  await expect.element(control).toBeChecked();
  await expect.element(page.getByText('Updraft hides your own aircraft.')).toBeVisible();

  await control.click();
  expect(onChange).toHaveBeenLastCalledWith(false);
});
