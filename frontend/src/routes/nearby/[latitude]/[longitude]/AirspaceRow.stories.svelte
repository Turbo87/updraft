<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import { AIRSPACE_BROWSER_FIXTURE } from '#lib/map/airspace.fixture.js';
  import AirspaceRow from './AirspaceRow.svelte';

  const [controlZone, radioZone] = AIRSPACE_BROWSER_FIXTURE.features;

  const { Story } = defineMeta({
    title: 'Map inspector/AirspaceRow',
    component: AirspaceRow,
    parameters: {
      docs: {
        description: {
          component:
            'An airspace row shows the name, the type, the class and the primary frequency of an airspace. The upper and the lower limit are on the right, with the upper limit on top. An unclassified airspace shows no class. The row links to the airspace details.',
        },
      },
    },
    args: { airspace: controlZone, altitudeUnit: 'ft', locale: 'en' },
  });
</script>

<Story name="With frequency" />
<Story name="Unlimited, without frequency" args={{ airspace: radioZone }} />
<Story
  name="Unnamed and unclassified"
  args={{
    airspace: {
      ...controlZone,
      properties: { ...controlZone.properties, name: undefined, icaoClass: 8 },
    },
  }}
/>
