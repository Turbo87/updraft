<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import { loadFixture, takeoffMassFixture } from '#lib/load.fixture.js';
  import { pilotsFixture } from '#lib/pilots.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import CrewScreen from './CrewScreen.svelte';

  const { Story } = defineMeta({
    title: 'Screens/Crew and baggage',
    component: CrewScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      seats: 'tandem',
      pilot: pilotsFixture().pilots[0]!,
      load: loadFixture({ takeoffMass: takeoffMassFixture() }),
      wingLoading: 33.1,
      units: metricUnits,
      onChangeLoad: async () => {},
      onChangePilot: async () => {},
      onEnterEmptyMass: () => {},
    },
  });
</script>

<Story name="One seat" args={{ seats: 'one' }} />
<Story name="Pilot in the front seat" />
<Story
  name="Pilot in the rear seat"
  args={{
    load: loadFixture({
      secondPerson: { mass: 70, inFront: true },
      baggage: 5,
      takeoffMass: takeoffMassFixture([
        { part: { type: 'secondPerson' }, kilograms: 70 },
        { part: { type: 'baggage' }, kilograms: 5 },
      ]),
    }),
  }}
/>
<Story
  name="Seats side by side"
  args={{
    seats: 'sideBySide',
    load: loadFixture({ secondPerson: { mass: 70, inFront: false } }),
  }}
/>
