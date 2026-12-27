<script module lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';

  import { zoneFixture } from '#lib/task/zones.fixture.js';
  import preview from '../../../.storybook/preview';
  import PointSheet from './PointSheet.svelte';
  import {
    AACHEN,
    FREE_POINT,
    MARBURG,
    PADERBORN,
    taskFixture,
    waypointFeature,
  } from './task.fixture';

  const { Story } = preview.meta({
    title: 'Components/PointSheet',
    component: PointSheet,
    render: template,
    args: {
      ...pointProps(1),
      waypoints: [AACHEN, MARBURG, PADERBORN].map(waypointFeature),
      distanceUnit: 'km',
      isTaskTarget: true,
      size: 'half',
      onCoveredArea: () => {},
      onZone: () => {},
      onReplace: () => {},
      onBack: () => {},
      onClose: () => {},
    },
  });

  /** Returns the properties for a point of a task that flies to its second point. */
  function pointProps(index: number, second: NavigationTarget = MARBURG) {
    let { task, taskEditor } = taskFixture([AACHEN, second, PADERBORN, AACHEN]);
    return { point: taskEditor.points[index], task, taskEditor };
  }

  function ownZoneProps() {
    let props = pointProps(1);
    props.point.zone = zoneFixture();
    return props;
  }
</script>

{#snippet template(args: ComponentProps<typeof PointSheet>)}
  <div class="map-placeholder"><PointSheet {...args} /></div>
{/snippet}

<Story name="Next point" />
<Story name="Start" args={pointProps(0)} />
<Story
  name="Long name"
  args={pointProps(1, { ...MARBURG, name: 'Donaueschingen-Villingen Segelfluggelände' })}
/>
<Story name="Free point" args={pointProps(1, FREE_POINT)} />
<Story name="Own zone" args={ownZoneProps()} />
<Story name="Failed save" args={{ onSave: () => {} }} />

<style>
  .map-placeholder {
    position: relative;
    height: 44rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
