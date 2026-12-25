<script module lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { WaypointFeature } from '#lib/waypoints.js';

  import { createRawSnippet } from 'svelte';

  import { waypointsFixture } from '#lib/map/waypoint.fixture.js';
  import preview from '../../../.storybook/preview';
  import { AACHEN, MARBURG, PADERBORN, taskFixture } from './task.fixture';
  import TaskSheet from './TaskSheet.svelte';

  const { Story } = preview.meta({
    title: 'Components/TaskSheet',
    component: TaskSheet,
    render: template,
    args: {
      ...taskFixture([AACHEN, MARBURG, PADERBORN, AACHEN]),
      distanceUnit: 'km',
      replaying: false,
      waypoints: waypointsFixture.features as WaypointFeature[],
      waypointsFailed: false,
      onRetryWaypoints: () => {},
      size: 'full',
      onCoveredArea: () => {},
      onSelect: () => {},
      onClose: () => {},
      actions: createRawSnippet(() => ({ render: () => '<span>Actions</span>' })),
    },
  });

  function changedTask() {
    let { task, taskEditor } = taskFixture([AACHEN, MARBURG, PADERBORN]);
    taskEditor.reverse();
    return { task, taskEditor };
  }
</script>

{#snippet template(args: ComponentProps<typeof TaskSheet>)}
  <div class="map-placeholder"><TaskSheet {...args} /></div>
{/snippet}

<Story name="Default" />
<Story name="Empty task" args={taskFixture([])} />
<Story
  name="Long names"
  args={taskFixture([
    { ...AACHEN, name: 'Donaueschingen-Villingen Segelfluggelände' },
    { ...MARBURG, name: 'Llanfairpwllgwyngyllgogerychwyrn' },
  ])}
/>
<Story name="Undo and redo" args={{ ...changedTask(), showsHistory: true }} />
<Story name="Replay" args={{ replaying: true }} />
<Story name="Failed save" args={{ onSave: () => {} }} />
<Story name="Failed waypoints" args={{ waypoints: [], waypointsFailed: true }} />

<style>
  .map-placeholder {
    position: relative;
    height: 44rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
