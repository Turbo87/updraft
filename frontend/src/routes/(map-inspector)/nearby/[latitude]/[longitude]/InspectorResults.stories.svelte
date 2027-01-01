<script module lang="ts">
  import { engineRunFixture } from '#lib/engine-run.fixture.js';
  import { AIRSPACE_BROWSER_FIXTURE } from '#lib/map/airspace.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import { TrafficStore } from '#lib/stores/traffic.svelte.js';
  import { publishedTaskFixture } from '#lib/task/task.fixture.js';
  import { AAT_RULES, AAT_ZONES } from '#lib/task/zones.fixture.js';
  import { trafficTarget } from '#lib/traffic.fixture.js';
  import preview from '../../../../../../.storybook/preview';
  import InspectorResults from './InspectorResults.svelte';

  const position = { latitudeDegrees: 50.82, longitudeDegrees: 6.18 };
  const waypoint = {
    type: 'Feature' as const,
    geometry: { type: 'Point' as const, coordinates: [6.18, 50.82] },
    properties: {
      id: 'story:0',
      sourceName: 'story.cup',
      name: 'Aachen Merzbrueck',
      kind: 5,
      elevationMeters: 189,
      frequency: '122.875',
      notes: '',
    },
  };
  const task = publishedTaskFixture({
    points: ['Aachen', 'Eupen', 'Dahlemer Binz', 'Aachen'].map((name, id) => ({
      id,
      target: { type: 'waypoint', name, ...position, elevationMeters: 0 },
    })),
    rules: AAT_RULES,
    zones: AAT_ZONES,
  });
  const ENGINE_START = Date.UTC(2026, 6, 4, 12, 32, 5);
  const empty = { type: 'ready' as const, items: [] };

  const { Story } = preview.meta({
    title: 'Map inspector/InspectorResults',
    component: InspectorResults,
    parameters: {
      docs: {
        description: {
          component:
            'The inspector results list the areas of the open task, engine runs, waypoints, airspaces, and traffic at the selected position, in this order. A kind without results has no section. One loading line shows until the waypoints, the airspaces, and the traffic are ready, so that no row moves while the user taps it. When nothing is at the position, a centered placeholder shows.',
        },
      },
    },
    args: {
      arrivals: new Map(),
      position,
      task,
      areas: [],
      trafficStore: new TrafficStore(),
      locale: 'en',
      ownship: null,
      units: metricUnits,
      climbAverageMethod: 'smoothed20s',
      engineRuns: [],
      now: ENGINE_START,
    },
  });
</script>

<Story
  name="All kinds"
  args={{
    areas: [1, 2],
    engineRuns: [engineRunFixture(ENGINE_START, ENGINE_START + 250_000)],
    waypoints: { type: 'ready', items: [waypoint] },
    airspaces: { type: 'ready', items: [AIRSPACE_BROWSER_FIXTURE.features[0]] },
    traffic: {
      type: 'ready',
      items: [
        {
          id: 'ABC123',
          target: trafficTarget('ABC123', { position, altitudeMslMeters: 1200 }),
          available: true,
        },
      ],
    },
  }}
/>
<Story
  name="Loading"
  args={{ waypoints: { type: 'loading' }, airspaces: empty, traffic: { type: 'loading' } }}
/>
<Story name="Nothing found" args={{ waypoints: empty, airspaces: empty, traffic: empty }} />
<Story
  name="Waypoint load failure"
  args={{ waypoints: { type: 'failed' }, airspaces: empty, traffic: empty }}
/>
