<script module lang="ts">
  import type { ComponentProps } from 'svelte';

  import preview from '../../../.storybook/preview';
  import { InsertionPreview } from './insertion-preview.svelte';
  import PreviewSheet from './PreviewSheet.svelte';
  import { AACHEN, MARBURG, PADERBORN, taskFixture } from './task.fixture';

  const { Story } = preview.meta({
    title: 'Components/PreviewSheet',
    component: PreviewSheet,
    render: template,
    args: {
      ...previewProps([AACHEN, MARBURG, PADERBORN, AACHEN]),
      distanceUnit: 'km',
      size: 'half',
      onCoveredArea: () => {},
      onOtherLeg: () => {},
      onInsert: () => {},
      onCancel: () => {},
      onSelect: () => {},
    },
  });

  /** Returns the properties for a new point near Marburg and Paderborn. */
  function previewProps(
    targets: Parameters<typeof taskFixture>[0],
    name = 'Korbach',
  ): Pick<ComponentProps<typeof PreviewSheet>, 'point' | 'task' | 'taskEditor'> {
    let { task, taskEditor } = taskFixture(targets);
    let insertion = new InsertionPreview(taskEditor);
    insertion.show({ ...AACHEN, name, latitudeDegrees: 51.3, longitudeDegrees: 8.9 });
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
  args={previewProps([AACHEN, MARBURG, PADERBORN], 'Donaueschingen-Villingen Segelfluggelände')}
/>

<style>
  .map-placeholder {
    position: relative;
    height: 44rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
