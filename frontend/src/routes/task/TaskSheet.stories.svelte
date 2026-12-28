<script module lang="ts">
  import type { ComponentProps } from 'svelte';

  import { createRawSnippet } from 'svelte';

  import { localTime } from '#lib/task/task.fixture.js';
  import { AAT_RULES, AAT_ZONES } from '#lib/task/zones.fixture.js';
  import preview from '../../../.storybook/preview';
  import {
    AACHEN,
    FREE_POINT,
    MARBURG,
    PADERBORN,
    taskFixture,
    waypointFeature,
  } from './task.fixture';
  import TaskSheet from './TaskSheet.svelte';

  const { Story } = preview.meta({
    title: 'Components/TaskSheet',
    component: TaskSheet,
    render: template,
    args: {
      ...taskFixture([AACHEN, MARBURG, PADERBORN, AACHEN]),
      waypoints: [AACHEN, MARBURG, PADERBORN].map(waypointFeature),
      distanceUnit: 'km',
      replaying: false,
      size: 'full',
      onCoveredArea: () => {},
      onAdd: () => {},
      onTasks: () => {},
      onRules: () => {},
      onSelect: () => {},
      onNew: () => {},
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
<Story name="Free point" args={taskFixture([AACHEN, FREE_POINT, PADERBORN, AACHEN])} />
<Story
  name="AAT"
  args={taskFixture([AACHEN, MARBURG, PADERBORN], {
    rules: AAT_RULES,
    zones: AAT_ZONES,
  })}
/>
<Story
  name="Reached and skipped points"
  args={taskFixture([AACHEN, MARBURG, PADERBORN, AACHEN], {
    target: 3,
    progress: { reached: [localTime(12, 15, 7), null, localTime(14, 2, 30), null] },
  })}
/>
<Story name="Undo and redo" args={{ ...changedTask(), showsHistory: true }} />
<Story
  name="Long name"
  args={taskFixture([AACHEN, MARBURG, PADERBORN, AACHEN], {
    name: 'Club championship 2026, day 3, alternative task B',
  })}
/>
<Story name="Replay" args={{ replaying: true }} />
<Story name="Failed save" args={{ onSave: () => {} }} />
<Story
  name="Waypoints not loaded"
  args={{ ...taskFixture([AACHEN]), onRetryWaypoints: () => {} }}
/>

<style>
  .map-placeholder {
    position: relative;
    height: 44rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
