<script module lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';

  import { AAT_RULES, AAT_ZONES } from '#lib/task/zones.fixture.js';
  import preview from '../../../.storybook/preview';
  import { InsertionPreview } from './insertion-preview.svelte';
  import PreviewSheet from './PreviewSheet.svelte';
  import {
    AACHEN,
    FREE_POINT,
    MARBURG,
    PADERBORN,
    taskFixture,
    waypointFeature,
  } from './task.fixture';

  const KORBACH = { ...AACHEN, name: 'Korbach', latitudeDegrees: 51.3, longitudeDegrees: 8.9 };

  const { Story } = preview.meta({
    title: 'Components/PreviewSheet',
    component: PreviewSheet,
    render: template,
    args: {
      ...previewProps([AACHEN, MARBURG, PADERBORN, AACHEN]),
      waypoints: [AACHEN, MARBURG, PADERBORN].map(waypointFeature),
      distanceUnit: 'km',
      size: 'half',
      onCoveredArea: () => {},
      onOtherLeg: () => {},
      onInsert: () => {},
      onCancel: () => {},
      onSelect: () => {},
    },
  });

  /** Returns the properties for a new point, which is near Marburg and Paderborn by default. */
  function previewProps(
    targets: Parameters<typeof taskFixture>[0],
    target: NavigationTarget = KORBACH,
    change: Parameters<typeof taskFixture>[1] = {},
  ): Pick<ComponentProps<typeof PreviewSheet>, 'point' | 'task' | 'taskEditor'> {
    let { task, taskEditor } = taskFixture(targets, change);
    let insertion = new InsertionPreview(taskEditor, () => task.zones);
    insertion.show(target);
    return { point: insertion.current!, task, taskEditor };
  }
</script>

{#snippet template(args: ComponentProps<typeof PreviewSheet>)}
  <div class="map-placeholder"><PreviewSheet {...args} /></div>
{/snippet}

<Story name="Several legs" />
<Story name="One leg" args={previewProps([AACHEN, PADERBORN])} />
<Story
  name="Long name"
  args={previewProps([AACHEN, MARBURG, PADERBORN], {
    ...KORBACH,
    name: 'Donaueschingen-Villingen Segelfluggelände',
  })}
/>
<Story
  name="AAT"
  args={previewProps([AACHEN, MARBURG, PADERBORN], KORBACH, { rules: AAT_RULES, zones: AAT_ZONES })}
/>
<Story name="Free point" args={previewProps([AACHEN, MARBURG, PADERBORN], FREE_POINT)} />

<style>
  .map-placeholder {
    position: relative;
    height: 44rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
