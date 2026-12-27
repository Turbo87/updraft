<script module lang="ts">
  import type { ComponentProps } from 'svelte';

  import { AAT_RULES, AAT_ZONES } from '#lib/task/zones.fixture.js';
  import preview from '../../../.storybook/preview';
  import {
    AACHEN,
    FREE_POINT,
    MARBURG,
    otherTaskFixture,
    PADERBORN,
    taskFixture,
  } from './task.fixture';
  import TaskListSheet from './TaskListSheet.svelte';

  const now = Date.UTC(2026, 11, 27, 12);
  const day = 24 * 60 * 60 * 1000;
  const longName = { ...MARBURG, name: 'Llanfairpwllgwyngyllgogerychwyrn' };

  const { Story } = preview.meta({
    title: 'Components/TaskListSheet',
    component: TaskListSheet,
    render: template,
    args: {
      ...taskFixture([AACHEN, MARBURG, PADERBORN, AACHEN]),
      otherTasks: [
        otherTaskFixture([AACHEN, PADERBORN, AACHEN], {
          id: 'aat',
          name: 'Task B',
          rules: AAT_RULES,
          zones: AAT_ZONES,
          editedAt: now - day,
        }),
        otherTaskFixture([AACHEN, longName, FREE_POINT, longName, AACHEN], {
          id: 'long',
          name: 'Club championship 2026, day 3, alternative task B',
          editedAt: now - 21 * day,
        }),
        otherTaskFixture([AACHEN, MARBURG], { id: 'goal', editedAt: now - 500 * day }),
        otherTaskFixture([AACHEN], { id: 'start' }),
      ],
      distanceUnit: 'km',
      now,
      size: 'full',
      onCoveredArea: () => {},
      onOpen: () => {},
      onEdit: () => {},
      removedTasks: [],
      onUndoRemoval: () => {},
      onTakeoff: () => {},
      onNew: () => {},
      onBack: () => {},
      onClose: () => {},
    },
  });
</script>

{#snippet template(args: ComponentProps<typeof TaskListSheet>)}
  <div class="map-placeholder"><TaskListSheet {...args} /></div>
{/snippet}

<Story name="Default" />
<Story
  name="Task at takeoff"
  args={taskFixture([AACHEN, MARBURG, FREE_POINT, PADERBORN, AACHEN], {
    name: 'Task A',
    atTakeoff: otherTaskFixture([AACHEN, MARBURG, PADERBORN, AACHEN], {
      id: 'takeoff',
      name: 'Task A',
    }),
  })}
/>
<Story name="Empty open task" args={taskFixture([])} />
<Story
  name="Removed tasks"
  args={{
    ...taskFixture([]),
    removedTasks: [
      { task: otherTaskFixture([AACHEN, MARBURG, AACHEN], { id: 'open' }), wasOpen: true },
      {
        task: otherTaskFixture([AACHEN, MARBURG, AACHEN], {
          id: 'removed',
          name: 'Club championship 2026, day 3, alternative task B',
          editedAt: now - 2 * day,
        }),
        wasOpen: false,
      },
    ],
  }}
/>

<style>
  .map-placeholder {
    position: relative;
    height: 44rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
