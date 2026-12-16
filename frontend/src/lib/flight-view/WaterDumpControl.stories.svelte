<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import { glidePerformanceFixture } from '#lib/glide-performance.fixture.js';
  import WaterDumpControl from './WaterDumpControl.svelte';

  const performance = glidePerformanceFixture({
    water: [
      { name: 'Wing', capacityLiters: 190, liters: 124 },
      { name: 'Tail', capacityLiters: 5.5, liters: 3.6 },
    ],
    dump: { running: true, remainingSeconds: 117.8 },
  });

  const { Story } = defineMeta({
    title: 'Flight View/WaterDumpControl',
    component: WaterDumpControl,
    args: { performance, unit: 'L', setWaterDump: async () => {}, onOpenPerformance: () => {} },
  });
</script>

<Story name="Liters" />
<Story name="US gallons" args={{ unit: 'US gal' }} />
