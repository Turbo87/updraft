import type { ComponentProps } from 'svelte';
import type { WeglideGlider } from '#lib/client/index.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { TrafficType } from '#lib/protocol/generated/TrafficType.js';

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../app.css';

import { FakeClient } from '#lib/client/fake.js';
import { gpsFixture, instrumentsFixture } from '#lib/instruments.fixture.js';
import { FlightTrack } from '#lib/map/flight-track.svelte.js';
import { trafficClimbColor } from '#lib/map/traffic.js';
import { metricUnits } from '#lib/settings.fixture.js';
import { TrafficStore } from '#lib/stores/traffic.svelte.js';
import { enteredValues, trafficRecord, trafficTarget } from '#lib/traffic.fixture.js';
import { withViewport } from '#lib/viewport.fixture.js';
import {
  weglideFlight,
  weglideFlightTrack,
  weglideGlider,
  weglidePilot,
  weglideTrackPoint,
} from '#lib/weglide.fixture.js';
import TrafficDetails from './TrafficDetails.svelte';

const target = trafficTarget('ABC123', {
  identity: { frequency: '123.450' },
  altitudeMslMeters: 1180,
  climb: { average20s: 2, average30s: 0, normalizedEma: -1, smoothed20s: 1 },
  groundSpeedMetersPerSecond: 30,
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
    'Ground speed': '108 km/h',
    'Received by': 'FLARM',
    ID: 'ABC123',
  });
});

it('shows no cell for an unknown value', async () => {
  let id = 'random:ABC123';
  let unknown = trafficTarget(id, { source: 'ogn', altitudeMslMeters: null });
  await renderDetails({ id, traffic: createStore(unknown) });

  expect(readValues()).toEqual({ 'Received by': 'WeGlide Live', ID: 'RANDOM ABC123' });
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

it('shows the ground speed in the selected unit', async () => {
  await renderDetails({ units: { ...metricUnits, speed: 'kt' } });

  expect(readValues()['Ground speed']).toBe('58 kt');
});

it('shows a ground speed of zero', async () => {
  let landed = { ...target, groundSpeedMetersPerSecond: 0 };
  await renderDetails({ traffic: createStore(landed) });

  expect(readValues()['Ground speed']).toBe('0 km/h');
});

it('updates the values and hides the climb and the ground speed of a stale target', async () => {
  let traffic = createStore(target);
  await renderDetails({ traffic });

  let upserts = [{ ...target, altitudeMslMeters: 1200, stale: true }];
  traffic.apply({ topic: 'traffic', value: { type: 'delta', value: { upserts, removed: [] } } });

  await expect.poll(readValues).toMatchObject({
    Altitude: '1200 m MSL',
    'Above ground': '930 m',
  });
  expect(readValues()).not.toHaveProperty('Climb');
  expect(readValues()).not.toHaveProperty('Ground speed');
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

it('hides the values of a target that is not in the traffic after a seek', async () => {
  let traffic = createStore(target);
  await renderDetails({ traffic });
  await expect.poll(readValues).toHaveProperty('Above ground');

  traffic.clearHistory();
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [] } });
  await expect.poll(readValues).toEqual({
    Frequency: '123.450 MHz',
    'Received by': 'FLARM',
    ID: 'ABC123',
  });

  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [{ ...target }] } });
  await expect.poll(readValues).toHaveProperty('Climb');
  expect(readValues()).toMatchObject({ Altitude: '1180 m MSL', 'Above ground': '910 m' });
});

describe('the altitude graph', () => {
  let now = 1_000_000;
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ['performance', 'setInterval', 'clearInterval'] });
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  function receive(
    traffic: TrafficStore,
    seconds: number,
    altitudeMslMeters: number | null,
    overrides: Partial<PublishedTrafficTarget> = {},
  ) {
    let positionTimeMilliseconds = now + seconds * 1000;
    let upserts = [{ ...target, altitudeMslMeters, positionTimeMilliseconds, ...overrides }];
    traffic.apply({ topic: 'traffic', value: { type: 'delta', value: { upserts, removed: [] } } });
  }

  function receiveOwnship(traffic: TrafficStore, altitudeMeters: number) {
    let gps = gpsFixture({ altitudeMeters });
    traffic.apply({ topic: 'instruments', value: instrumentsFixture({ gps }) });
  }

  /** Returns the texts of the graph with `|` between them, or `undefined` without a graph. */
  function readGraph(): string | undefined {
    let texts = document.querySelectorAll('figure > :not(figcaption) span:not(.unit)');
    if (!document.querySelector('figure')) return undefined;
    return [...texts].map(({ textContent }) => textContent.trim()).join('|');
  }

  it('appears with the second altitude', async () => {
    let traffic = createStore();
    receive(traffic, 0, 1200);
    await renderDetails({ traffic });
    expect(readGraph()).toBeUndefined();

    receive(traffic, 1, 1210);
    await expect.poll(readGraph).toBe('1150|1250|1210m|90 s ago|60|30|now');
    let caption = page.getByRole('figure', { name: 'Altitude in the last 2 minutes' });
    await expect.element(caption).toBeInTheDocument();
  });

  it('shows the ownship while the line of the target does not become too flat', async () => {
    let traffic = createStore();
    receive(traffic, 0, 1200);
    receiveOwnship(traffic, 1000);
    receive(traffic, 1, 1210);
    await renderDetails({ traffic });
    expect(readGraph()).toContain('You');

    vi.advanceTimersByTime(1000);
    receiveOwnship(traffic, 500);
    receive(traffic, 2, 1220);
    await expect.poll(readGraph).not.toContain('You');
  });

  it('ends at the last contact of a target that left the traffic', async () => {
    let traffic = createStore();
    receive(traffic, 0, 1200);
    receive(traffic, 1, 1210);
    await renderDetails({ traffic });
    let removed = { upserts: [], removed: [target.id] };
    traffic.apply({ topic: 'traffic', value: { type: 'delta', value: removed } });

    vi.advanceTimersByTime(59_000);
    await expect.poll(readGraph).toContain('now');
    vi.advanceTimersByTime(12 * 60_000);
    await expect.poll(readGraph).toBe('1150|1250|1210m|13|12 min ago');
    vi.advanceTimersByTime(48 * 60_000);
    await expect.poll(readGraph).toBe('1150|1250|1210m|1 h ago');
  });

  it('hides the name of the ownship when its altitude is more than 20 seconds old', async () => {
    let traffic = createStore();
    receive(traffic, 0, 1200);
    receiveOwnship(traffic, 1100);
    receive(traffic, 20, 1210);
    await renderDetails({ traffic });
    expect(readGraph()).toContain('You');

    receive(traffic, 21, 1210);
    await expect.poll(readGraph).not.toContain('You');
    expect(document.querySelector('path.ownship')).not.toBeNull();
  });

  it('marks the last altitude as stale when new reports have no altitude', async () => {
    let traffic = createStore();
    receive(traffic, 0, 1200);
    receive(traffic, 1, 1210);
    await renderDetails({ traffic });
    let isStale = () => document.querySelector('figure circle')!.classList.contains('stale');
    expect(isStale()).toBe(false);

    receive(traffic, 2, null);
    await expect.poll(isStale).toBe(true);
  });

  it('has climb colors only for traffic that climbs in thermals', async () => {
    let colors = async (trafficType: TrafficType) => {
      let traffic = createStore();
      for (let seconds of [0, 10, 20])
        receive(traffic, seconds, 1200 + 3 * seconds, { trafficType });
      let { unmount } = await renderDetails({ traffic });
      let stops = [...document.querySelectorAll('figure stop')];
      let colors = new Set(stops.map((stop) => stop.getAttribute('stop-color')));
      await unmount();
      return [...colors];
    };

    expect(await colors('glider')).toEqual([trafficClimbColor(3)]);
    expect(await colors('towPlane')).toEqual([trafficClimbColor(0)]);
  });

  it('shows the average and the gain of a climb, and the loss of a glide', async () => {
    let traffic = createStore();
    let altitude = 1200;
    for (let seconds = 0; seconds <= 100; seconds++) {
      receive(traffic, seconds, altitude);
      altitude += seconds < 50 ? 3 : -2;
    }
    let readLabels = () =>
      [...document.querySelectorAll('figure p:not(.measure)')].map((label) =>
        label.textContent.trim().replace(/\s+/g, ' '),
      );

    await withViewport(async () => {
      await page.viewport(400, 800);
      let { rerender } = await renderDetails({ traffic });
      await expect.poll(readLabels).toEqual(['+3.0 150 m', '−100 m']);

      await rerender({ units: { ...metricUnits, verticalSpeed: 'ft/min', altitude: 'ft' } });
      await expect.poll(readLabels).toEqual(['+591 490 ft', '−330 ft']);
    });
  });

  it('starts with the altitudes from WeGlide before the first received one', async () => {
    let traffic = createStore();
    receive(traffic, 0, 1200, { source: 'ogn' });
    let weglide = { glider: null, picture: null, loading: false, flightTrack: null };
    let { rerender } = await renderDetails({ traffic, weglide });
    expect(readGraph()).toBeUndefined();

    let parts = [[weglideTrackPoint(0, 1400), weglideTrackPoint(200, 1200)]];
    let track = weglideFlightTrack({ serverUnixMilliseconds: 200_000, parts });
    let flightTrack = new FlightTrack(track, now);
    await rerender({ weglide: { ...weglide, flightTrack } });
    await expect.poll(readGraph).toBe('1300|1400|1200m|4 min ago|3|2|1|now');
    expect(document.querySelectorAll('path.target:not(.light)')).toHaveLength(1);
    expect(document.querySelector('path.gap')).toBeNull();
  });

  it('is empty after a seek', async () => {
    let traffic = createStore();
    receive(traffic, 100, 1200);
    receive(traffic, 101, 1210);
    await renderDetails({ traffic });
    expect(readGraph()).toBeDefined();

    traffic.clearHistory();
    receive(traffic, 50, 1100);
    await expect.poll(readGraph).toBeUndefined();
  });
});

describe('the data from WeGlide', () => {
  let link = page.getByRole('link');
  let readPicture = () => document.querySelector('a img')?.getAttribute('src');
  let takeoff = new Intl.DateTimeFormat('en', { timeStyle: 'short' }).format(
    weglideFlight().takeoffUnixMilliseconds,
  );

  function weglide(glider: WeglideGlider | null, loading = false) {
    return { glider, picture: glider?.pilot?.picture ?? null, loading, flightTrack: null };
  }

  it('shows the flight in the selected units, and a link to it with the pilot', async () => {
    let { rerender } = await renderDetails({ weglide: weglide(weglideGlider()) });
    expect(readValues()).toMatchObject({
      Distance: '268 km',
      Average: '90 km/h',
      [`Takeoff ${takeoff}`]: 'Unterwössen',
    });
    await expect.element(link).toHaveTextContent('Lena Vogt Live flight on WeGlide');
    await expect.element(link).toHaveAttribute('href', 'https://www.weglide.org/live/ABC123');
    expect(readPicture()).toBe(weglidePilot().picture);

    await rerender({ units: { ...metricUnits, distance: 'nm', speed: 'kt' } });
    expect(readValues()).toMatchObject({ Distance: '145 nm', Average: '49 kt' });
  });

  it('hides a distance of zero with its average speed', async () => {
    let flight = weglideFlight({ distanceMeters: 0, averageSpeedMetersPerSecond: 0 });
    await renderDetails({ weglide: weglide(weglideGlider({ flight })) });

    expect(readValues()).toHaveProperty(`Takeoff ${takeoff}`);
    expect(readValues()).not.toHaveProperty('Distance');
    expect(readValues()).not.toHaveProperty('Average');
  });

  it('shows the takeoff time without a known airfield', async () => {
    let flight = weglideFlight({ airfield: null });
    await renderDetails({ weglide: weglide(weglideGlider({ flight })) });

    expect(readValues()).toMatchObject({ Takeoff: takeoff });
  });

  it('shows only the pilot before the takeoff', async () => {
    let pilot = weglidePilot({ picture: null });
    let { rerender } = await renderDetails({ weglide: weglide({ flight: null, pilot }) });
    expect(readValues()).not.toHaveProperty('Distance');
    await expect.element(link).toHaveTextContent('Lena Vogt Live flight on WeGlide');
    expect(readPicture()).toBeUndefined();

    await rerender({ weglide: weglide({ flight: null, pilot: null }) });
    await expect.element(link).not.toBeInTheDocument();
  });

  it('shows the link without a known pilot', async () => {
    await renderDetails({ weglide: weglide(weglideGlider({ pilot: null })) });

    await expect.element(link).toHaveTextContent('Live flight on WeGlide');
    await expect.element(link).toHaveAttribute('href', 'https://www.weglide.org/live/ABC123');
  });

  it('uses the pilot in the edit form only without another received pilot', async () => {
    let entered = { values: undefined, onSave: async () => {} };
    let pilot = page.getByRole('textbox', { name: 'Pilot' });
    let known = trafficTarget('ABC123', {
      received: { pilot: { text: 'Jane Doe', source: 'database' } },
    });
    let traffic = createStore(known);
    await renderDetails({ traffic, entered, weglide: weglide(weglideGlider()) });
    await page.getByRole('button', { name: 'Edit data' }).click();
    await expect.element(pilot).toHaveValue('Jane Doe');

    let upserts = [trafficTarget('ABC123')];
    traffic.apply({ topic: 'traffic', value: { type: 'delta', value: { upserts, removed: [] } } });
    await expect.element(pilot).toHaveValue('Lena Vogt');
  });

  it.each(['with', 'without'])('keeps the places of the other parts %s a graph', async (graph) => {
    let traffic = createStore(target);
    if (graph === 'with') {
      let upserts = [{ ...target, altitudeMslMeters: 1190, positionTimeMilliseconds: 1000 }];
      traffic.apply({
        topic: 'traffic',
        value: { type: 'delta', value: { upserts, removed: [] } },
      });
    }
    let buddy = { radioId: target.id, records: {}, onChange: async () => {} };
    let { rerender } = await renderDetails({ traffic, buddy, weglide: weglide(null, true) });
    let readPlaces = () =>
      [page.getByRole('group', { name: 'Buddy' }), page.getByText('Received by')].map(
        (part) => part.element().getBoundingClientRect().top,
      );
    await expect.poll(readValues).toHaveProperty('Above ground');
    expect(document.querySelector('figure') !== null).toBe(graph === 'with');
    expect(document.querySelectorAll('.placeholder')).toHaveLength(2);
    let places = readPlaces();

    await rerender({ weglide: weglide(weglideGlider()) });
    expect(readPlaces()).toEqual(places);
    let long = weglideFlight({ airfield: 'Agathazeller Moos/Sonthofen' });
    await rerender({ weglide: weglide(weglideGlider({ flight: long })) });
    expect(readPlaces()).toEqual(places);
    // Only the parts below the missing link move up, by the height of the link and its gap.
    await rerender({ weglide: weglide(null) });
    let [buddyPlace, receiverPlace] = places;
    expect(readPlaces()).toEqual([buddyPlace, receiverPlace! - 68]);
    expect(document.querySelectorAll('.placeholder')).toHaveLength(0);
  });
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

it('shows the note, and edits the data only of a target that can have a record', async () => {
  let onSave = vi.fn().mockResolvedValue(undefined);
  let values = enteredValues({ note: 'Tow pilot' });
  let traffic = createStore(target);
  let { rerender } = await renderDetails({ traffic, entered: { values, onSave } });
  let note = page.getByText('Tow pilot');
  let edit = page.getByRole('button', { name: 'Edit data' });
  await expect.element(note).toBeVisible();
  await edit.click();
  await expect.element(page.getByRole('dialog', { name: 'Edit ABC123' })).toBeVisible();
  await page.getByRole('button', { name: 'Close' }).click();

  // The core publishes no new identity for a target that left the traffic.
  let update = { type: 'delta' as const, value: { upserts: [], removed: [target.id] } };
  traffic.apply({ topic: 'traffic', value: update });
  await expect.element(edit).toBeDisabled();
  await expect.element(note).toBeVisible();

  await rerender({ entered: undefined });
  await expect.element(edit).not.toBeInTheDocument();
  await expect.element(note).not.toBeInTheDocument();
});

it('shows the buddy colors only for a target that can be a buddy', async () => {
  let onChange = vi.fn().mockResolvedValue(undefined);
  let records = { ABC123: trafficRecord({ buddyColor: 'cyan' }) };
  let { rerender } = await renderDetails({ buddy: { radioId: 'ABC123', records, onChange } });
  let group = page.getByRole('group', { name: 'Buddy' });

  await group.getByRole('button', { name: 'Cyan' }).click();
  expect(onChange).toHaveBeenCalledExactlyOnceWith(null);

  await rerender({ buddy: undefined });
  await expect.element(group).not.toBeInTheDocument();
});
