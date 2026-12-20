<script module lang="ts">
  import type * as GeoJSON from 'geojson';
  import type { GeoJSONSource, Map } from 'maplibre-gl';

  import { INFOBOX_INSTRUMENTS } from '#lib/flight-view/infobox/instruments.fixture.js';
  import { AIRSPACE_BROWSER_FIXTURE } from '#lib/map/airspace.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import preview from '../../../../../.storybook/preview';
  import AirspaceDetails from './AirspaceDetails.svelte';

  function createMap({ data, error }: { data?: GeoJSON.FeatureCollection; error?: Error }): Map {
    let source = data
      ? {
          async getData() {
            if (error) throw error;
            return data;
          },
        }
      : undefined;

    return {
      getSource: () => source as GeoJSONSource | undefined,
      isSourceLoaded: () => source !== undefined,
      off: () => {},
      on: () => {},
    } as unknown as Map;
  }

  const { Story } = preview.meta({
    title: 'Airspace details/AirspaceDetails',
    component: AirspaceDetails,
    args: {
      units: metricUnits,
      instruments: INFOBOX_INSTRUMENTS,
      qnh: 1008,
      horizontalDistance: { meters: 3210, stale: false },
      id: '1:0:0',
      locale: 'en',
      map: createMap({ data: AIRSPACE_BROWSER_FIXTURE }),
    },
    parameters: {
      docs: {
        description: {
          component:
            'The airspace details query the MapLibre airspace source by feature ID and show the relation box, the altitude bar, the limits in the display unit, and the radio box above the reference section. Loading remains visible until the source is ready. A failed source offers a retry action. An unknown feature ID shows the not-found state.',
        },
      },
    },
  });
</script>

<Story name="Ready" />

<Story name="Loading" args={{ map: createMap({}) }} />

<Story
  name="Load failure"
  args={{ map: createMap({ data: AIRSPACE_BROWSER_FIXTURE, error: new Error('Load failed') }) }}
/>

<Story name="Not found" args={{ id: '1:0:999' }} />
