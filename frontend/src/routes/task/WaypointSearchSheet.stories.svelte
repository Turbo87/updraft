<script module lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { WaypointFeature } from '#lib/waypoints.js';

  import { waypointsFixture } from '#lib/map/waypoint.fixture.js';
  import preview from '../../../.storybook/preview';
  import { AACHEN, MARBURG, PADERBORN, taskFixture } from './task.fixture';
  import WaypointSearchSheet from './WaypointSearchSheet.svelte';

  const { taskEditor } = taskFixture([MARBURG, AACHEN, PADERBORN]);
  const waypoints = waypointsFixture.features as WaypointFeature[];
  const longName = {
    ...waypoints[0],
    properties: {
      ...waypoints[0].properties,
      id: 'long',
      name: 'Donaueschingen-Villingen Segelfluggelände',
    },
  };

  const { Story } = preview.meta({
    title: 'Components/WaypointSearchSheet',
    component: WaypointSearchSheet,
    render: template,
    args: {
      taskEditor,
      waypoints: [...waypoints, longName],
      onRetry: () => {},
      glider: null,
      distanceUnit: 'km',
      size: 'full',
      onCoveredArea: () => {},
      onPick: () => {},
      onBack: () => {},
      onClose: () => {},
    },
  });
</script>

{#snippet template(args: ComponentProps<typeof WaypointSearchSheet>)}
  <div class="map-placeholder"><WaypointSearchSheet {...args} /></div>
{/snippet}

<Story name="Add a point" />
<Story name="Replace a point" args={{ replaced: taskEditor.points[1] }} />
<Story name="Empty task without a position" args={{ taskEditor: taskFixture([]).taskEditor }} />
<Story name="No waypoint files" args={{ waypoints: [] }} />
<Story name="Failed waypoints" args={{ waypoints: 'failed' }} />

<style>
  .map-placeholder {
    position: relative;
    height: 44rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
