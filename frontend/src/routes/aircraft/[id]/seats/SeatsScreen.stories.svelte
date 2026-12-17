<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import { fleetFixture } from '#lib/aircraft.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import SeatsScreen from './SeatsScreen.svelte';

  const [, ask21] = fleetFixture().aircraft;

  const { Story } = defineMeta({
    title: 'Screens/Aircraft seats',
    component: SeatsScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      aircraft: ask21!,
      units: metricUnits,
      backHref: '/aircraft',
      backLabel: 'Back to the aircraft',
      onChange: async () => {},
    },
  });
</script>

<Story name="Preset" />
<Story name="Unknown" args={{ aircraft: { ...ask21!, seats: null, presetSeats: null } }} />
