<script module lang="ts">
  import { AIRSPACE_BROWSER_FIXTURE } from '#lib/map/airspace.fixture.js';
  import preview from '../../../../../../.storybook/preview';
  import AirspaceRow from './AirspaceRow.svelte';

  const [controlZone, radioZone] = AIRSPACE_BROWSER_FIXTURE.features;

  const { Story } = preview.meta({
    title: 'Map inspector/AirspaceRow',
    component: AirspaceRow,
    parameters: {
      docs: {
        description: {
          component:
            'An airspace row shows an outline of the airspace shape in its map color, with the selected position marked. Next to it are the name, a badge with the class letter, the type and the primary frequency. The upper and the lower limit are on the right, with the upper limit on top. An unclassified airspace has no badge. A warning level colors the left edge. The row links to the airspace details.',
        },
      },
    },
    args: {
      airspace: controlZone,
      position: { latitudeDegrees: 50.82, longitudeDegrees: 6.17 },
      altitudeUnit: 'ft',
      locale: 'en',
    },
  });
</script>

<Story name="With frequency" />
<Story
  name="Unlimited, without frequency"
  args={{ airspace: radioZone, position: { latitudeDegrees: 50.82, longitudeDegrees: 6.19 } }}
/>
<Story
  name="Unnamed and unclassified"
  args={{
    airspace: {
      ...controlZone,
      properties: { ...controlZone.properties, name: undefined, icaoClass: 8 },
    },
  }}
/>
<Story name="Warning: inside" args={{ warning: 'inside' }} />
<Story name="Warning: near" args={{ warning: 'near' }} />
<Story name="Warning: approaching" args={{ warning: 'approaching' }} />
