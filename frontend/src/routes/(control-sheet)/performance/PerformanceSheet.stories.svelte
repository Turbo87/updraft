<script module lang="ts">
  import type { ComponentProps } from 'svelte';

  import { defineMeta } from '@storybook/sveltekit';

  import { glidePerformanceFixture } from '#lib/glide-performance.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import PerformanceSheet from './PerformanceSheet.svelte';

  async function fail(): Promise<void> {
    throw new Error('Could not change the value');
  }

  const { Story } = defineMeta({
    title: 'Components/PerformanceSheet',
    component: PerformanceSheet,
    render: template,
    args: {
      performance: glidePerformanceFixture({ macCready: 1.5, bugs: 10 }),
      units: metricUnits,
      setMacCready: async () => {},
      setBugs: async () => {},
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
  name="Other units"
  args={{
    units: { ...metricUnits, speed: 'kt', verticalSpeed: 'ft/min', wingLoading: 'lb/ft²' },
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
<Story name="Failed change" args={{ setMacCready: fail, setBugs: fail }} />

<style>
  .map-placeholder {
    position: relative;
    height: 30rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
