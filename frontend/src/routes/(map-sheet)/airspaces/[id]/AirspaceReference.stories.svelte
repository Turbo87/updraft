<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import { AIRSPACE_BROWSER_FIXTURE } from '#lib/map/airspace.fixture.js';
  import AirspaceReference from './AirspaceReference.svelte';

  const [complete, minimal] = AIRSPACE_BROWSER_FIXTURE.features;

  const { Story } = defineMeta({
    title: 'Airspace details/AirspaceReference',
    component: AirspaceReference,
    parameters: {
      docs: {
        description: {
          component:
            'The reference section shows the full data of an airspace as the source publishes it. A field without data is absent. The limits show the official unit, then the display unit if it differs. A flight level also shows its approximate altitude above mean sea level for the QNH.',
        },
      },
    },
    args: {
      properties: complete.properties,
      altitudeUnit: 'm',
      qnh: 1008,
      locale: 'en',
    },
  });
</script>

<Story name="Complete" />
<Story name="Minimal" args={{ properties: minimal.properties }} />
<Story
  name="Flight levels"
  args={{
    properties: {
      ...minimal.properties,
      name: 'ED-R43A ECKERNFOERDER BUCHT MON-FRI+',
      lowerLimit: { referenceDatum: 2, unit: 6, value: 65 },
      upperLimit: { referenceDatum: 2, unit: 6, value: 100 },
    },
  }}
/>
