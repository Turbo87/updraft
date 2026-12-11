<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import AirspaceRelation from './AirspaceRelation.svelte';

  const { Story } = defineMeta({
    title: 'Airspace details/AirspaceRelation',
    component: AirspaceRelation,
    args: {
      horizontalDistance: 3210,
      vertical: { position: 'below', meters: 320, stale: false },
      altitudeUnit: 'm',
      distanceUnit: 'km',
    },
    parameters: {
      docs: {
        description: {
          component:
            'The relation box shows the horizontal distance from the ownship to an airspace and the height of the ownship above or below it. "Inside" replaces a distance if the ownship is inside. An unknown value shows a dash.',
        },
      },
    },
  });
</script>

<Story name="Below" />
<Story
  name="Above"
  args={{ vertical: { position: 'above', meters: 1234, stale: false }, altitudeUnit: 'ft' }}
/>
<Story
  name="Inside"
  args={{ horizontalDistance: 0, vertical: { position: 'inside', stale: false } }}
/>
<Story name="Stale" args={{ vertical: { position: 'below', meters: 320, stale: true } }} />
<Story name="No data" args={{ horizontalDistance: null, vertical: null }} />
