<script module lang="ts">
  import { pilotsFixture } from '#lib/pilots.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import preview from '../../../.storybook/preview';
  import PilotScreen from './PilotScreen.svelte';

  const { Story } = preview.meta({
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
