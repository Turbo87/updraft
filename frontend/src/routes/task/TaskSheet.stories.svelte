<script module lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
  import type { WaypointFeature } from '#lib/waypoints.js';

  import { createRawSnippet } from 'svelte';

  import { waypointsFixture } from '#lib/map/waypoint.fixture.js';
  import { NavigationStore } from '#lib/stores/navigation.svelte.js';
  import { TaskEditor } from '#lib/stores/task-editor.svelte.js';
  import preview from '../../../.storybook/preview';
  import TaskSheet from './TaskSheet.svelte';

  const { Story } = preview.meta({
    title: 'Components/TaskSheet',
    component: TaskSheet,
    render: template,
    args: {
      ...taskProps(['Aachen Merzbrück', 'Marburg', 'Paderborn', 'Aachen Merzbrück']),
      replaying: false,
      waypoints: waypointsFixture.features as WaypointFeature[],
      waypointsFailed: false,
      onRetryWaypoints: () => {},
      size: 'full',
      onCoveredArea: () => {},
      onClose: () => {},
      actions: createRawSnippet(() => ({ render: () => '<span>Actions</span>' })),
    },
  });

  /** Builds a task that flies to its second point. */
  function taskProps(names: string[]) {
    let points = names.map((name, id): TaskPoint => {
      let position = { latitudeDegrees: 50.8, longitudeDegrees: 6.2, elevationMeters: 190 };
      return { id, target: { type: 'waypoint', name, ...position } };
    });
    let navigation = new NavigationStore();
    let start = { unixMilliseconds: Date.UTC(2026, 5, 20, 10, 15) };
    navigation.task = {
      points,
      nextId: points.length,
      target: points[1]?.id ?? null,
      progress: { reached: 1, start: points.length ? start : null, finish: null },
    };
    let client = { changeTask: async () => true };
    return { task: navigation.task, taskEditor: new TaskEditor(client, navigation) };
  }
</script>

{#snippet template(args: ComponentProps<typeof TaskSheet>)}
  <div class="map-placeholder"><TaskSheet {...args} /></div>
{/snippet}

<Story name="Default" />
<Story name="Empty task" args={taskProps([])} />
<Story
  name="Long names"
  args={taskProps([
    'Donaueschingen-Villingen Segelfluggelände',
    'Llanfairpwllgwyngyllgogerychwyrn',
  ])}
/>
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
