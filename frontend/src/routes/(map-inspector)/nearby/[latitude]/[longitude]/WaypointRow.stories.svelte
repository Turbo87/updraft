<script module lang="ts">
  import type { WaypointFeature } from '#lib/waypoints.js';

  import { INFOBOX_INSTRUMENTS } from '#lib/flight-view/infobox/instruments.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import preview from '../../../../../../.storybook/preview';
  import WaypointRow from './WaypointRow.svelte';

  const airfield: WaypointFeature = {
    type: 'Feature',
    geometry: { type: 'Point', coordinates: [6.186, 50.79] },
    properties: {
      id: '1:0:0',
      sourceName: 'story.cup',
      name: 'Aachen Merzbrueck',
      kind: 5,
      elevationMeters: 189,
      frequency: '122.875',
      notes: '',
      runwayDirection: 80,
    },
  };
  const mountainTop: WaypointFeature = {
    type: 'Feature',
    geometry: { type: 'Point', coordinates: [6.41, 50.63] },
    properties: {
      id: '1:0:1',
      sourceName: 'story.cup',
      name: 'Hohes Venn',
      kind: 7,
      elevationMeters: 694,
      frequency: '',
      notes: '',
    },
  };

  const { Story } = preview.meta({
    title: 'Map inspector/WaypointRow',
    component: WaypointRow,
    parameters: {
      docs: {
        description: {
          component:
            'A waypoint row shows the waypoint symbol, the name, the elevation, the frequency and the notes or the waypoint type. The arrival height and the distance from the ownship are on the right. The arrival height has the color of its status: reachable, below the reserve or unreachable. A stale arrival height is grey. The symbol of a landable waypoint has the same color as its arrival height, and it is violet without an arrival. A waypoint without an arrival shows only the distance. Without a GPS position, the row shows no distance. The row links to the waypoint details.',
        },
      },
    },
    args: {
      waypoint: airfield,
      ownship: INFOBOX_INSTRUMENTS.gps,
      arrival: { marginMeters: 412, status: 'reachable', stale: false },
      units: metricUnits,
    },
  });
</script>

<Story name="Reachable" />
<Story
  name="Below reserve"
  args={{ arrival: { marginMeters: -85, status: 'belowReserve', stale: false } }}
/>
<Story
  name="Unreachable"
  args={{ arrival: { marginMeters: -640, status: 'unreachable', stale: false } }}
/>
<Story
  name="Stale arrival"
  args={{ arrival: { marginMeters: 412, status: 'reachable', stale: true } }}
/>
<Story name="Other waypoint" args={{ waypoint: mountainTop, arrival: undefined }} />
<Story name="Without position" args={{ ownship: null, arrival: undefined }} />
