<script module lang="ts">
  import type { WaypointFeature } from '#lib/waypoints.js';

  import { defineMeta } from '@storybook/sveltekit';

  import { INFOBOX_INSTRUMENTS } from '#lib/flight-view/infobox/instruments.fixture.js';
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

  const { Story } = defineMeta({
    title: 'Map inspector/WaypointRow',
    component: WaypointRow,
    parameters: {
      docs: {
        description: {
          component:
            'A waypoint row shows the waypoint symbol, the name, the elevation, the frequency and the notes or the waypoint type. The distance from the ownship is on the right. Without a GPS position, the row shows no distance. The row links to the waypoint details.',
        },
      },
    },
    args: {
      waypoint: airfield,
      ownship: INFOBOX_INSTRUMENTS.gps,
      units: { altitude: 'm', distance: 'km', speed: 'km/h', verticalSpeed: 'm/s' },
    },
  });
</script>

<Story name="Landable" />
<Story name="Other waypoint" args={{ waypoint: mountainTop }} />
<Story name="Without position" args={{ ownship: null }} />
