<script module lang="ts">
  import type { ComponentProps } from 'svelte';

  import { glidePerformanceFixture } from '#lib/glide-performance.fixture.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import { EMPTY_INSTRUMENTS } from '#lib/stores/instruments.svelte.js';
  import preview from '../../../../.storybook/preview';
  import { flightInfoboxes } from './fields';
  import InfoboxDock from './InfoboxDock.svelte';
  import { INFOBOX_INSTRUMENTS } from './instruments.fixture';

  const units = metricUnits;
  const performance = glidePerformanceFixture({ macCready: 1.5 });
  const { Story } = preview.meta({
    title: 'Flight View/InfoboxDock',
    component: InfoboxDock,
    parameters: { layout: 'fullscreen' },
  });
</script>

{#snippet template(args: ComponentProps<typeof InfoboxDock>)}
  <div class="preview">
    <div class="map-placeholder"></div>
    <InfoboxDock {...args} />
  </div>
{/snippet}

<Story
  name="Current and stale"
  args={{ infoboxes: flightInfoboxes(INFOBOX_INSTRUMENTS, performance, units) }}
  {template}
/>
<Story
  name="Unavailable"
  args={{ infoboxes: flightInfoboxes(EMPTY_INSTRUMENTS, performance, units) }}
  {template}
/>

<style>
  .preview {
    display: flex;
    flex-direction: column;
    height: 100vh;
  }
  .map-placeholder {
    flex: 1;
    background: var(--color-screen-surface-sunken);
  }
  @media (orientation: landscape) {
    .preview {
      flex-direction: row;
    }
  }
</style>
