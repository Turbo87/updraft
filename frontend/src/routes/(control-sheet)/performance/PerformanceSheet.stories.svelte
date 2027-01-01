<script module lang="ts">
  import type { ComponentProps } from 'svelte';

  import { glidePerformanceFixture } from '#lib/glide-performance.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import preview from '../../../../.storybook/preview';
  import PerformanceSheet from './PerformanceSheet.svelte';

  async function fail(): Promise<void> {
    throw new Error('Could not change the value');
  }

  const water = [
    { name: 'Wing', capacityLiters: 150, liters: 100 },
    { name: 'Outer wing', capacityLiters: 38, liters: 25 },
    { name: 'Tail', capacityLiters: 5.8, liters: 3 },
  ];

  const dump = { running: false, remainingSeconds: 200 };

  const { Story } = preview.meta({
    title: 'Components/PerformanceSheet',
    component: PerformanceSheet,
    render: template,
    args: {
      performance: glidePerformanceFixture({ macCready: 1.5, bugs: 10, water, dump }),
      units: metricUnits,
      setMacCready: async () => {},
      useAutomaticMacCready: async () => {},
      setBugs: async () => {},
      setWater: async () => {},
      setTankWater: async () => {},
      setWaterDump: async () => {},
      onCoveredArea: () => {},
      onClose: () => {},
    },
  });
</script>

{#snippet template(args: ComponentProps<typeof PerformanceSheet>)}
  <div class="map-placeholder"><PerformanceSheet {...args} /></div>
{/snippet}

<Story name="Default" />
<Story
  name="Automatic MC"
  args={{ performance: glidePerformanceFixture({ macCreadySource: 'climbs', water, dump }) }}
/>
<Story
  name="Dump"
  args={{
    performance: glidePerformanceFixture({ water, dump: { running: true, remainingSeconds: 200 } }),
  }}
/>
<Story
  name="Without a dump time"
  args={{ performance: glidePerformanceFixture({ water, dump: null }) }}
/>
<Story
  name="One tank"
  args={{ performance: glidePerformanceFixture({ water: water.slice(0, 1), dump }) }}
/>
<Story
  name="Without tanks"
  args={{ performance: glidePerformanceFixture({ water: [], dump: null }) }}
/>
<Story
  name="Other units"
  args={{
    units: {
      ...metricUnits,
      speed: 'kt',
      verticalSpeed: 'ft/min',
      wingLoading: 'lb/ft²',
      volume: 'US gal',
    },
  }}
/>
<Story
  name="Without a polar"
  args={{
    performance: glidePerformanceFixture({
      speedToFlyMetersPerSecond: null,
      glideRatio: null,
      wingLoadingKilogramsPerSquareMeter: null,
    }),
  }}
/>
<Story
  name="Failed change"
  args={{
    setMacCready: fail,
    useAutomaticMacCready: fail,
    setBugs: fail,
    setWater: fail,
    setTankWater: fail,
    setWaterDump: fail,
  }}
/>

<style>
  .map-placeholder {
    position: relative;
    height: 30rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
