import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { metricUnits } from '#lib/settings.fixture.js';

import '../../../app.css';

import { InstrumentsStore } from '#lib/stores/instruments.svelte.js';
import { TrafficStore } from '#lib/stores/traffic.svelte.js';
import { trafficTarget } from '#lib/traffic.fixture.js';
import { withViewport } from '#lib/viewport.fixture.js';
import TrafficDetails from './TrafficDetails.svelte';

it.each([413, 544, 915])('lays out traffic detail cards at width %s', async (width) => {
  await withViewport(async (root) => {
    await page.viewport(width, 600);
    root.style.setProperty('--safe-area-left', '24px');
    root.style.setProperty('--safe-area-right', '12px');
    let traffic = new TrafficStore();
    traffic.apply({
      topic: 'traffic',
      value: {
        type: 'snapshot',
        value: [
          trafficTarget('ABC123', {
            position: { latitudeDegrees: 50.82, longitudeDegrees: 6.24 },
            altitudeMslMeters: 1180,
            trackDegrees: 241,
          }),
        ],
      },
    });
    await render(TrafficDetails, {
      backLabel: 'Back',
      id: 'ABC123',
      locale: 'en',
      onBack: () => {},
      instruments: new InstrumentsStore(),
      traffic,
      units: metricUnits,
    });
    let lists = [...document.querySelectorAll('dl')];
    expect(lists).toHaveLength(2);
    for (let list of lists) {
      let bounds = list.getBoundingClientRect();
      let sectionBounds = list.closest('section')!.getBoundingClientRect();
      expect([bounds.left, bounds.right]).toEqual(
        width <= 544 ? [0, width] : [sectionBounds.left, sectionBounds.right],
      );
      let row = list.children[1];
      expect([getComputedStyle(row).paddingLeft, getComputedStyle(row).paddingRight]).toEqual(
        width <= 544 ? ['44px', '32px'] : ['20px', '20px'],
      );
      expect(getComputedStyle(row).borderTopWidth).toBe('1px');
    }
    let summaryBounds = document.querySelector('.summary')!.getBoundingClientRect();
    let sectionBounds = lists[0].closest('section')!.getBoundingClientRect();
    expect([summaryBounds.left, summaryBounds.right]).toEqual([
      sectionBounds.left,
      sectionBounds.right,
    ]);
    expect(sectionBounds.top - summaryBounds.bottom).toBe(24);
  });
});

it('shows available identity fields and follows database replacements', async () => {
  let traffic = new TrafficStore();
  let target = trafficTarget('ABC123', {
    position: { latitudeDegrees: 50.82, longitudeDegrees: 6.24 },
    altitudeMslMeters: 1180,
    trackDegrees: 241,
  });
  let record = {
    flarmId: 'ABC123',
    callSign: 'EL',
    registration: 'D-TEST',
    planeType: 'AS 33',
    pilotName: 'Example Pilot',
    airfield: 'Example Airfield',
    frequency: '123.450',
  };
  traffic.apply({
    topic: 'traffic',
    value: { type: 'snapshot', value: [{ ...target, flarmnet: record }] },
  });
  await render(TrafficDetails, {
    backLabel: 'Back',
    id: target.id,
    locale: 'en',
    onBack: () => {},
    instruments: new InstrumentsStore(),
    traffic,
    units: metricUnits,
  });
  let region = page.getByRole('region', { name: 'Identity' });
  await expect.element(region).toBeVisible();
  let rows = [...region.element().querySelectorAll('dl > div')].map((row) => [
    row.querySelector('dt')!.textContent,
    row.querySelector('dd')!.textContent,
  ]);
  expect(Object.fromEntries(rows)).toMatchInlineSnapshot(`
    {
      "Aircraft model": "AS 33",
      "Airfield": "Example Airfield",
      "Callsign": "EL",
      "FLARM ID": "ABC123",
      "Frequency": "123.450",
      "Pilot": "Example Pilot",
      "Registration": "D-TEST",
    }
  `);
  traffic.apply({
    topic: 'traffic',
    value: {
      type: 'snapshot',
      value: [
        {
          ...target,
          flarmnet: { ...record, callSign: '', pilotName: '', airfield: '', frequency: '' },
        },
      ],
    },
  });
  await expect.element(region.getByText('Pilot', { exact: true })).not.toBeInTheDocument();
  await expect.element(region.getByText('Callsign', { exact: true })).not.toBeInTheDocument();
  await expect.element(region.getByText('Airfield', { exact: true })).not.toBeInTheDocument();
  await expect.element(region.getByText('Frequency', { exact: true })).not.toBeInTheDocument();
  await expect.element(region.getByText('D-TEST', { exact: true })).toBeVisible();
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
  await expect.element(region).not.toBeInTheDocument();
});

it('prefers broadcast identity fields and uses FlarmNet for missing fields', async () => {
  let traffic = new TrafficStore();
  let target = trafficTarget('ABC123', {
    position: { latitudeDegrees: 50.82, longitudeDegrees: 6.24 },
    altitudeMslMeters: 1180,
    trackDegrees: 241,
    broadcastIdentity: { callsign: 'LIVE', aircraftType: 'ASW 27' },
    flarmnet: {
      flarmId: 'ABC123',
      callSign: 'DB',
      registration: 'D-TEST',
      planeType: 'AS 33',
      pilotName: 'Example Pilot',
      airfield: 'Example Airfield',
      frequency: '123.450',
    },
  });
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });

  await render(TrafficDetails, {
    backLabel: 'Back',
    id: target.id,
    locale: 'en',
    onBack: () => {},
    instruments: new InstrumentsStore(),
    traffic,
    units: metricUnits,
  });

  let region = page.getByRole('region', { name: 'Identity' });
  let rows = [...region.element().querySelectorAll('dl > div')].map((row) => [
    row.querySelector('dt')!.textContent,
    row.querySelector('dd')!.textContent,
  ]);
  expect(Object.fromEntries(rows)).toMatchObject({
    Callsign: 'LIVE',
    Registration: 'D-TEST',
    'Aircraft model': 'ASW 27',
    Pilot: 'Example Pilot',
    Airfield: 'Example Airfield',
    Frequency: '123.450',
    'FLARM ID': 'ABC123',
  });
});

it('shows all signed climb estimates and updates their units and availability', async () => {
  let traffic = new TrafficStore();
  let target = trafficTarget('ABC123', {
    position: { latitudeDegrees: 50.82, longitudeDegrees: 6.24 },
    altitudeMslMeters: 1180,
    trackDegrees: 241,
    climb: { average20s: 2, average30s: 0, normalizedEma: -1, smoothed20s: 1 },
  });
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
  let screen = await render(TrafficDetails, {
    backLabel: 'Back',
    id: target.id,
    locale: 'en',
    onBack: () => {},
    instruments: new InstrumentsStore(),
    traffic,
    units: metricUnits,
  });
  function values() {
    return [...document.querySelectorAll('.climb')].map((row) => row.textContent?.trim());
  }
  await expect.poll(values).toEqual(['+2.0 m/s', '0.0 m/s', '-1.0 m/s', '+1.0 m/s']);
  await screen.rerender({
    units: { ...metricUnits, verticalSpeed: 'ft/min' },
  });
  await expect.poll(values).toEqual(['+394 ft/min', '0 ft/min', '-197 ft/min', '+197 ft/min']);
  await screen.rerender({
    units: { ...metricUnits, verticalSpeed: 'kt' },
  });
  traffic.apply({
    topic: 'traffic',
    value: {
      type: 'delta',
      value: {
        upserts: [
          {
            ...target,
            climb: { average20s: -2, average30s: 0.001, normalizedEma: 3, smoothed20s: -1 },
          },
        ],
        removed: [],
      },
    },
  });
  await expect.poll(values).toEqual(['-3.9 kt', '0.0 kt', '+5.8 kt', '-1.9 kt']);

  traffic.apply({
    topic: 'traffic',
    value: { type: 'delta', value: { upserts: [{ ...target, stale: true }], removed: [] } },
  });
  await expect.poll(() => document.querySelectorAll('.climb.stale').length).toBe(4);
  traffic.apply({
    topic: 'traffic',
    value: { type: 'delta', value: { upserts: [], removed: [target.id] } },
  });
  await expect.poll(values).toEqual(['+3.9 kt', '0.0 kt', '-1.9 kt', '+1.9 kt']);
  await expect.poll(() => document.querySelectorAll('.climb.stale').length).toBe(4);

  traffic.apply({
    topic: 'traffic',
    value: { type: 'delta', value: { upserts: [{ ...target, climb: undefined }], removed: [] } },
  });
  await expect.poll(values).toEqual(['—', '—', '—', '—']);
});

it('advances the age of the position between two reports', async () => {
  vi.useFakeTimers({ toFake: ['performance', 'setInterval', 'clearInterval'] });
  try {
    let traffic = new TrafficStore();
    let target = trafficTarget('ABC123', { positionAgeSeconds: 57 });
    traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
    await render(TrafficDetails, {
      backLabel: 'Back',
      id: target.id,
      locale: 'en',
      onBack: () => {},
      instruments: new InstrumentsStore(),
      traffic,
      units: metricUnits,
    });
    let age = page.getByRole('definition').filter({ hasText: /^\d+ (s|min)$/ });
    await expect.element(age).toHaveTextContent('57 s');
    vi.advanceTimersByTime(4_000);
    await expect.element(age).toHaveTextContent('1 min');

    let upserts = [{ ...target, positionAgeSeconds: 2 }];
    traffic.apply({ topic: 'traffic', value: { type: 'delta', value: { upserts, removed: [] } } });
    await expect.element(age).toHaveTextContent('2 s');
  } finally {
    vi.useRealTimers();
  }
});

it('shows the age of a target that went silent before the page opened', async () => {
  vi.useFakeTimers({ toFake: ['performance', 'setInterval', 'clearInterval'] });
  try {
    let traffic = new TrafficStore();
    let target = trafficTarget('ABC123', { positionAgeSeconds: 5, stale: true });
    traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
    vi.advanceTimersByTime(40_000);
    await renderDetails(traffic, target.id);

    await expect.element(positionAge()).toHaveTextContent('45 s');
  } finally {
    vi.useRealTimers();
  }
});

it('advances the age of the position in a replay', async () => {
  vi.useFakeTimers({ toFake: ['performance', 'setInterval', 'clearInterval'] });
  try {
    let traffic = new TrafficStore();
    let target = trafficTarget('ABC123', { positionAgeSeconds: 2 });
    let report = () =>
      traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [{ ...target }] } });
    let clock = (seconds: number) =>
      traffic.apply({
        topic: 'replay',
        value: {
          fileName: 'Flight.igc',
          unixMilliseconds: 1_783_168_772_000 + seconds * 1000,
          seek: null,
          playback: 'playing',
          speed: 50,
        },
      });
    clock(100);
    report();
    await renderDetails(traffic, target.id);
    await expect.element(positionAge()).toHaveTextContent('2 s');

    clock(130);
    vi.advanceTimersByTime(1_000);
    await expect.element(positionAge()).toHaveTextContent('32 s');

    // The clock stands still during a pause.
    vi.advanceTimersByTime(10_000);
    await expect.element(positionAge()).toHaveTextContent('32 s');

    // A seek back ends with an earlier clock and a new snapshot.
    clock(10);
    report();
    await expect.element(positionAge()).toHaveTextContent('2 s');
  } finally {
    vi.useRealTimers();
  }
});

it('shows the source of an OGN target and its name as the callsign', async () => {
  let traffic = new TrafficStore();
  let target = trafficTarget('ABC123', { source: 'ogn', ognName: 'AB' });
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
  await render(TrafficDetails, {
    backLabel: 'Back',
    id: target.id,
    locale: 'en',
    onBack: () => {},
    instruments: new InstrumentsStore(),
    traffic,
    units: metricUnits,
  });

  await expect.element(page.getByText('OGN', { exact: true })).toBeVisible();
  let identity = page.getByRole('region', { name: 'Identity' });
  await expect.element(identity).toHaveTextContent(/Callsign\s*AB/);
});

function renderDetails(traffic: TrafficStore, id: string) {
  return render(TrafficDetails, {
    backLabel: 'Back',
    id,
    locale: 'en',
    onBack: () => {},
    instruments: new InstrumentsStore(),
    traffic,
    units: metricUnits,
  });
}

function positionAge() {
  return page.getByRole('definition').filter({ hasText: /^\d+ (s|min|h)$/ });
}
