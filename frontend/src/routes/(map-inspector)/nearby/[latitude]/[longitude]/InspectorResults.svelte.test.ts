import type { ComponentProps } from 'svelte';

import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { metricUnits } from '#lib/settings.fixture.js';

import '../../../../../app.css';

import { AIRSPACE_BROWSER_FIXTURE } from '#lib/map/airspace.fixture.js';
import { TrafficStore } from '#lib/stores/traffic.svelte.js';
import { trafficTarget } from '#lib/traffic.fixture.js';
import InspectorResults from './InspectorResults.svelte';

const position = { latitudeDegrees: 50.82, longitudeDegrees: 6.18 };
const waypoint = {
  type: 'Feature' as const,
  geometry: { type: 'Point' as const, coordinates: [6.18, 50.82] },
  properties: {
    id: 'test:0',
    sourceName: 'test.cup',
    name: 'Test airfield',
    kind: 2,
    elevationMeters: 60,
    frequency: '',
    notes: '',
  },
};
const airspace = AIRSPACE_BROWSER_FIXTURE.features[0];
const traffic = {
  id: 'ABC123',
  target: trafficTarget('ABC123', { position, altitudeMslMeters: 1200 }),
  available: true,
};
const empty = { type: 'ready' as const, items: [] };

type Props = ComponentProps<typeof InspectorResults>;

function renderResults(results: Pick<Props, 'waypoints' | 'airspaces' | 'traffic'>) {
  return render(InspectorResults, {
    ...results,
    trafficStore: new TrafficStore(),
    arrivals: new Map(),
    position,
    locale: 'en',
    ownship: null,
    units: metricUnits,
    climbAverageMethod: 'smoothed20s',
  });
}

function headings(): string[] {
  return page
    .getByRole('heading')
    .all()
    .map((heading) => heading.element().textContent);
}

describe('InspectorResults.svelte', () => {
  it('shows one loading line until all results are ready', async () => {
    await renderResults({
      waypoints: { type: 'loading' },
      airspaces: { type: 'ready', items: [airspace] },
      traffic: empty,
    });

    await expect.element(page.getByText('Loading results…')).toBeVisible();
    expect(headings()).toEqual([]);
  });

  it('shows only the kinds with results, waypoints first', async () => {
    await renderResults({
      waypoints: { type: 'ready', items: [waypoint] },
      airspaces: empty,
      traffic: { type: 'ready', items: [traffic] },
    });

    expect(headings()).toEqual(['Waypoints', 'Traffic']);
    await expect.element(page.getByRole('link', { name: /Test airfield/ })).toBeVisible();
    await expect.element(page.getByRole('link', { name: /ABC123/ })).toBeVisible();
  });

  it('keeps the airspace before the traffic', async () => {
    await renderResults({
      waypoints: empty,
      airspaces: { type: 'ready', items: [airspace] },
      traffic: { type: 'ready', items: [traffic] },
    });

    expect(headings()).toEqual(['Airspaces', 'Traffic']);
  });

  it('shows a placeholder when nothing is at the position', async () => {
    await renderResults({ waypoints: empty, airspaces: empty, traffic: empty });

    await expect.element(page.getByText('Nothing at this point')).toBeVisible();
    await expect.element(page.getByText('No airspace, waypoints, or traffic here.')).toBeVisible();
    expect(headings()).toEqual([]);
  });

  it('shows a waypoint load failure', async () => {
    await renderResults({ waypoints: { type: 'failed' }, airspaces: empty, traffic: empty });

    expect(headings()).toEqual(['Waypoints']);
    await expect.element(page.getByRole('alert')).toHaveTextContent('Could not load waypoints.');
  });
});
