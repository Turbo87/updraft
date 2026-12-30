<script module lang="ts">
  import type { ComponentProps } from 'svelte';

  import preview from '../../../.storybook/preview';
  import RulesSheet from './RulesSheet.svelte';
  import { AACHEN, MARBURG, PADERBORN, taskFixture } from './task.fixture';

  const { Story } = preview.meta({
    title: 'Components/RulesSheet',
    component: RulesSheet,
    render: template,
    args: {
      taskEditor: taskFixture([AACHEN, MARBURG, PADERBORN]).taskEditor,
      altitudeUnit: 'm',
      speedUnit: 'km/h',
      size: 'full',
      onCoveredArea: () => {},
      onBack: () => {},
      onClose: () => {},
    },
  });

  const rules = {
    ruleSet: 'aat',
    minimumMinutes: 180,
    maximumStartHeightMeters: 1500,
    maximumStartSpeedMetersPerSecond: 170 / 3.6,
    minimumFinishHeightMeters: 550,
  } as const;
</script>

{#snippet template(args: ComponentProps<typeof RulesSheet>)}
  <div class="map-placeholder"><RulesSheet {...args} /></div>
{/snippet}

<Story name="Racing" />
<Story
  name="AAT"
  args={{ taskEditor: taskFixture([AACHEN, MARBURG, PADERBORN], { rules }).taskEditor }}
/>

<style>
  .map-placeholder {
    position: relative;
    height: 44rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
