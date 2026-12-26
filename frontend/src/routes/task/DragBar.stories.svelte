<script module lang="ts">
  import type { ComponentProps } from 'svelte';

  import preview from '../../../.storybook/preview';
  import DragBar from './DragBar.svelte';
  import { AACHEN, MARBURG, PADERBORN, taskFixture } from './task.fixture';

  const { Story } = preview.meta({
    title: 'Components/DragBar',
    component: DragBar,
    render: template,
    args: {
      points: points('Marburg Schönstadt'),
      id: 1,
      y: 400,
      problem: null,
      covered: { bottom: 100, left: 0 },
      distanceUnit: 'km',
    },
  });

  function points(name: string) {
    return taskFixture([AACHEN, { ...MARBURG, name }, PADERBORN, AACHEN]).taskEditor.points;
  }
</script>

{#snippet template(args: ComponentProps<typeof DragBar>)}
  <div class="map-placeholder"><DragBar {...args} /></div>
{/snippet}

<Story name="Turnpoint" />
<Story name="Start" args={{ id: 0 }} />
<Story name="No waypoint" args={{ problem: 'No waypoint here' }} />
<Story name="Point near the top" args={{ y: 60 }} />
<Story name="Long name" args={{ points: points('Donaueschingen-Villingen Segelfluggelände') }} />

<style>
  .map-placeholder {
    position: relative;
    height: 30rem;
    overflow: hidden;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }
</style>
