<script module lang="ts">
  import type { ComponentProps } from 'svelte';

  import preview from '../../../.storybook/preview';
  import { AACHEN, MARBURG, otherTaskFixture, PADERBORN } from './task.fixture';
  import TaskDetailsSheet from './TaskDetailsSheet.svelte';

  const now = Date.UTC(2026, 11, 27, 12);
  const targets = [AACHEN, MARBURG, PADERBORN, AACHEN];

  const { Story } = preview.meta({
    title: 'Components/TaskDetailsSheet',
    component: TaskDetailsSheet,
    render: template,
    args: {
      task: otherTaskFixture(targets, { id: 'named', name: 'Task B', editedAt: now }),
      active: false,
      distanceUnit: 'km',
      now,
      rejected: false,
      size: 'full',
      onCoveredArea: () => {},
      onFocus: () => {},
      onRename: () => {},
      onCopy: () => {},
      onRemove: () => {},
      onBack: () => {},
      onClose: () => {},
    },
  });
</script>

{#snippet template(args: ComponentProps<typeof TaskDetailsSheet>)}
  <div class="map-placeholder"><TaskDetailsSheet {...args} /></div>
{/snippet}

<Story name="Named task" />
<Story
  name="Open task without a name"
  args={{ task: otherTaskFixture(targets, { id: 'open' }), active: true }}
/>

<style>
  .map-placeholder {
    position: relative;
    height: 44rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
