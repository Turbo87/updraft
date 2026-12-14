<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import { fleetFixture } from '#lib/aircraft.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import AircraftScreen from './AircraftScreen.svelte';

  const [ls8, ask21] = fleetFixture().aircraft;

  const { Story } = defineMeta({
    title: 'Screens/Aircraft',
    component: AircraftScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      aircraft: ls8!,
      active: true,
      units: metricUnits,
      presetConfigurations: [{ id: '15m-neo', name: '15 m neo winglets' }],
      onAddConfiguration: async () => {},
      onRemove: async () => {},
    },
  });
</script>

<Story name="Several configurations" />
<Story
  name="One configuration"
  args={{ aircraft: ask21!, active: false, presetConfigurations: [] }}
/>
