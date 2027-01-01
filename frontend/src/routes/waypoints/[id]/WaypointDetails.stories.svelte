<script module lang="ts">
  import type { WaypointFeature } from '#lib/waypoints.js';

  import { fn } from 'storybook/test';

  import preview from '../../../../.storybook/preview';
  import WaypointDetails from './WaypointDetails.svelte';

  const waypoint: WaypointFeature = {
    type: 'Feature',
    geometry: { type: 'Point', coordinates: [6, 50] },
    properties: {
      id: '1:0:0',
      sourceName: 'local.cup',
      name: 'Grass airfield',
      kind: 2,
      elevationMeters: 304.8,
      runwayDirection: 90,
      runwayLengthMeters: 800,
      runwayWidthMeters: 30,
      frequency: '123.500',
      notes: 'Circuit north of the airfield.\nCheck local procedures.',
    },
  };

  /** An aerial view of a field as a landscape image, and as a portrait image. */
  const images = [
    [800, 600],
    [600, 1200],
  ].map(([width, height]) => {
    let svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">
      <rect width="100%" height="100%" fill="#5b8c4a" />
      <rect x="20%" y="30%" width="60%" height="30%" fill="#c9b77c" />
      <path d="M0 ${height * 0.8}H${width}" stroke="#e8e4d8" stroke-width="12" />
    </svg>`;
    return `data:image/svg+xml,${encodeURIComponent(svg)}`;
  });

  const { Story } = preview.meta({
    title: 'Components/WaypointDetails',
    component: WaypointDetails,
    args: { waypoint, altitudeUnit: 'm', imageUrl: () => '', onBack: fn() },
    parameters: { layout: 'fullscreen' },
  });
</script>

<Story name="Complete" />
<Story name="Feet" args={{ altitudeUnit: 'ft' }} />
<Story
  name="Elevation from the terrain"
  args={{
    waypoint: {
      ...waypoint,
      properties: { ...waypoint.properties, elevationMeters: 0, terrainElevationMeters: 1649 },
    },
  }}
/>
<Story
  name="Missing elevation from the terrain"
  args={{
    waypoint: {
      ...waypoint,
      properties: {
        ...waypoint.properties,
        elevationMeters: undefined,
        terrainElevationMeters: 1649,
      },
    },
  }}
/>
<Story
  name="Unknown elevation"
  args={{
    waypoint: {
      ...waypoint,
      properties: { ...waypoint.properties, elevationMeters: undefined },
    },
  }}
/>
<Story
  name="Sparse"
  args={{
    waypoint: {
      ...waypoint,
      properties: {
        id: '1:0:0',
        sourceName: 'peaks.cup',
        name: 'Mountain top',
        kind: 7,
        elevationMeters: 1200,
        frequency: '',
        notes: '',
      },
    },
  }}
/>
<Story
  name="Images"
  args={{
    waypoint: { ...waypoint, properties: { ...waypoint.properties, imageCount: 3 } },
    // The last image cannot be shown.
    imageUrl: (_id: string, index: number) => images[index] ?? 'data:image/png;base64,',
  }}
/>
