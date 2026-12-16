<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import { glidePerformanceFixture } from '#lib/glide-performance.fixture.js';
  import { takeoffMassFixture } from '#lib/load.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import WaterScreen from './WaterScreen.svelte';

  const { Story } = defineMeta({
    title: 'Screens/Flight setup water',
    component: WaterScreen,
    parameters: { layout: 'fullscreen' },
    args: {
      performance: glidePerformanceFixture({
        water: [
          { name: 'Wing', capacityLiters: 190, liters: 150 },
          { name: 'Tail', capacityLiters: 5.5, liters: 4 },
        ],
        wingLoadingKilogramsPerSquareMeter: 47.8,
      }),
      takeoffMass: takeoffMassFixture([
        { part: { type: 'water', tank: 'Wing' }, kilograms: 150 },
        { part: { type: 'water', tank: 'Tail' }, kilograms: 4 },
      ]),
      units: metricUnits,
      setWater: async () => {},
      setTankWater: async () => {},
      onEnterEmptyMass: () => {},
    },
  });
</script>

<Story name="Several tanks" />
<Story
  name="One tank"
  args={{
    performance: glidePerformanceFixture({
      water: [{ name: 'Wing', capacityLiters: 190, liters: 150 }],
    }),
  }}
/>
