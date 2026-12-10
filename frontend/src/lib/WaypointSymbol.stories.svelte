<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import { WAYPOINT_KIND } from './waypoints';
  import WaypointSymbol from './WaypointSymbol.svelte';

  const symbols = [
    { label: 'Grass airfield', kind: WAYPOINT_KIND.AIRFIELD_GRASS },
    { label: 'Paved airfield', kind: WAYPOINT_KIND.AIRFIELD_SOLID },
    { label: 'Gliding airfield', kind: WAYPOINT_KIND.GLIDING_AIRFIELD },
    { label: 'Outlanding', kind: WAYPOINT_KIND.OUTLANDING },
    { label: 'Waypoint', kind: WAYPOINT_KIND.WAYPOINT },
    { label: 'Mountain pass', kind: WAYPOINT_KIND.MOUNTAIN_PASS },
    { label: 'Mountain top', kind: WAYPOINT_KIND.MOUNTAIN_TOP },
    { label: 'Paraglider takeoff', kind: WAYPOINT_KIND.PG_TAKEOFF },
    { label: 'Unknown', kind: WAYPOINT_KIND.UNKNOWN },
  ];

  const { Story } = defineMeta({
    title: 'Components/WaypointSymbol',
    component: WaypointSymbol,
    parameters: {
      layout: 'centered',
      docs: {
        description: {
          component:
            'Use a waypoint symbol to illustrate a waypoint with the same sprite as the map. The symbol is hidden from assistive technology because the surrounding row owns the accessible text. Landable waypoints are violet. Set `--waypoint-symbol-color` on a parent to give a landable symbol another color, such as its arrival status. A landable waypoint with a runway direction shows the runway, rotated clockwise from north. An outline in the symbol color keeps the white runway visible on a light background. The symbol is one em square by default. Set `--waypoint-symbol-size` on the component or a parent when a composition needs an explicit size.',
        },
      },
    },
  });
</script>

<Story name="Sprite catalogue" asChild>
  <div class="catalogue">
    {#each symbols as symbol (symbol.kind)}
      <div>
        <WaypointSymbol kind={symbol.kind} runwayDirection={80} />
        <span>{symbol.label}</span>
      </div>
    {/each}
  </div>
</Story>

<Story name="Large runways" asChild>
  <div class="large">
    <WaypointSymbol kind={WAYPOINT_KIND.AIRFIELD_SOLID} runwayDirection={80} />
    <WaypointSymbol kind={WAYPOINT_KIND.OUTLANDING} runwayDirection={130} />
  </div>
</Story>

<style>
  .catalogue {
    --waypoint-symbol-size: 1.5rem;

    display: grid;
    grid-template-columns: repeat(3, minmax(7rem, 1fr));
    gap: var(--space-6);
  }

  .catalogue > div {
    display: grid;
    justify-items: center;
    gap: var(--space-2);
    color: var(--color-text-muted);
    font: var(--text-caption);
  }

  .large {
    --waypoint-symbol-size: 4rem;

    display: flex;
    gap: var(--space-6);
  }
</style>
