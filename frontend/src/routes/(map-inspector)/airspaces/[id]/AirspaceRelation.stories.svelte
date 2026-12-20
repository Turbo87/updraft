<script module lang="ts">
  import preview from '../../../../../.storybook/preview';
  import AirspaceRelation from './AirspaceRelation.svelte';

  const { Story } = preview.meta({
    title: 'Airspace details/AirspaceRelation',
    component: AirspaceRelation,
    args: {
      horizontalDistance: { meters: 3210, stale: false },
      vertical: { position: 'below', meters: 320, stale: false },
      altitudeUnit: 'm',
      distanceUnit: 'km',
    },
    parameters: {
      docs: {
        description: {
          component:
            'The relation box shows the horizontal distance from the ownship to an airspace and the height of the ownship above or below it. "Inside" replaces a distance if the ownship is inside. An unknown value shows a dash. A warning level colors the whole box, and a stale value is then translucent instead of gray.',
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
  args={{
    horizontalDistance: { meters: 0, stale: false },
    vertical: { position: 'inside', stale: false },
  }}
/>
<Story
  name="Stale"
  args={{
    horizontalDistance: { meters: 3210, stale: true },
    vertical: { position: 'below', meters: 320, stale: true },
  }}
/>
<Story name="No data" args={{ horizontalDistance: null, vertical: null }} />
<Story
  name="Warning: inside"
  args={{
    horizontalDistance: { meters: 0, stale: false },
    vertical: { position: 'inside', stale: false },
    warning: 'inside',
  }}
/>
<Story
  name="Warning: near"
  args={{ horizontalDistance: { meters: 0, stale: false }, warning: 'near' }}
/>
<Story name="Warning: approaching" args={{ warning: 'approaching' }} />
<Story
  name="Warning: stale"
  args={{ vertical: { position: 'below', meters: 320, stale: true }, warning: 'near' }}
/>
<Story name="Warning: no data" args={{ horizontalDistance: null, warning: 'near' }} />
