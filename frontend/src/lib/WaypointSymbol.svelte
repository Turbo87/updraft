<script lang="ts">
  import { waypointSymbols } from './waypoint-symbols';
  import { LANDABLE_WAYPOINT_KINDS } from './waypoints';

  type Props = { kind: number; runwayDirection?: number };

  let { kind, runwayDirection }: Props = $props();
  let symbol = $derived(waypointSymbols[kind] ?? waypointSymbols[0]);
  let landable = $derived(LANDABLE_WAYPOINT_KINDS.includes(kind));
</script>

<span class={['waypoint-symbol', { landable }]} aria-hidden="true">
  <span class="shape" style:mask-image={`url("${symbol.image}")`}></span>
  {#if landable && runwayDirection !== undefined}
    <span class="runway" style:transform={`rotate(${runwayDirection}deg)`}></span>
  {/if}
</span>

<style>
  .waypoint-symbol {
    position: relative;
    display: block;
    flex: 0 0 auto;
    inline-size: var(--waypoint-symbol-size, 1em);
    block-size: var(--waypoint-symbol-size, 1em);
    color: var(--color-text);
  }
  .landable {
    color: var(--waypoint-symbol-color, var(--color-violet-700));
  }
  .shape {
    position: absolute;
    inset: 0;
    background: currentcolor;
    mask-position: center;
    mask-size: contain;
    mask-repeat: no-repeat;
  }
  /* The runway is a plain rectangle like the map runway sprite, five times as
     long as it is wide. A ring in the symbol color, like the map halo, keeps
     the runway ends visible outside the symbol shape. */
  .runway {
    position: absolute;
    top: 50%;
    left: 50%;
    width: 18.1%;
    height: 90.5%;
    translate: -50% -50%;
    background: white;
    box-shadow: 0 0 0 calc(var(--waypoint-symbol-size, 1em) * 0.035) currentcolor;
  }
</style>
