<script module lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';

  import { AAT_ZONES, RACING_ZONES } from '#lib/task/zones.fixture.js';
  import preview from '../../../.storybook/preview';
  import DragBar from './DragBar.svelte';
  import {
    AACHEN,
    FREE_POINT,
    MARBURG,
    PADERBORN,
    taskFixture,
    waypointFeature,
  } from './task.fixture';

  const { Story } = preview.meta({
    title: 'Components/DragBar',
    component: DragBar,
    render: template,
    args: {
      points: points(MARBURG),
      ruleSet: 'racing',
      zones: RACING_ZONES,
      id: 1,
      y: 400,
      problem: null,
      waypoints: [AACHEN, MARBURG, PADERBORN].map(waypointFeature),
      covered: { bottom: 100, left: 0 },
      distanceUnit: 'km',
    },
  });

  function points(second: NavigationTarget) {
    return taskFixture([AACHEN, second, PADERBORN, AACHEN]).taskEditor.points;
  }
</script>

{#snippet template(args: ComponentProps<typeof DragBar>)}
  <div class="map-placeholder"><DragBar {...args} /></div>
{/snippet}

<Story name="Turnpoint" />
<Story name="Start" args={{ id: 0 }} />
<Story name="Free point" args={{ points: points(FREE_POINT) }} />
<Story name="Place of a neighbor" args={{ problem: 'The next point is here' }} />
<Story name="AAT" args={{ ruleSet: 'aat', zones: AAT_ZONES }} />
<Story name="Point near the top" args={{ y: 60 }} />
<Story
  name="Long name"
  args={{ points: points({ ...MARBURG, name: 'Donaueschingen-Villingen Segelfluggelände' }) }}
/>

<style>
  .map-placeholder {
    position: relative;
    height: 30rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
