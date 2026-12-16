<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import { pilotsFixture } from '#lib/pilots.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import PilotScreen from './PilotScreen.svelte';

  const { Story } = defineMeta({
    title: 'Screens/Pilot',
    component: PilotScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      pilot: pilotsFixture().pilots[0]!,
      units: metricUnits,
      onChange: async () => {},
    },
  });
</script>

<Story name="New installation" />
<Story
  name="Own values"
  args={{ pilot: pilotsFixture({ name: 'Otto', mass: 92.5, secondPersonMass: 70 }).pilots[0]! }}
/>
