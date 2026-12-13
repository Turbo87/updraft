<script lang="ts">
  type Props = {
    /** Stripes fill the fin without a competition ID. */
    competitionId: string | null;
    /** Uses the colors for the filled surface of the active aircraft. */
    active?: boolean;
  };

  let { competitionId, active = false }: Props = $props();

  let fontSize = $derived([33, 33, 33, 24, 18][competitionId?.length ?? 0] ?? 15);
</script>

<!-- The competition ID on the tail fin, as on the real aircraft. The parent sets the width. -->
<svg class={{ active }} aria-hidden="true" viewBox="0 0 92 84">
  <path class="fin" d="M2 83V75q22-2 29-18L43 18q2-6 8-6h24q5 0 5 5l4 60q0 6-6 6z" />
  <path class="fin" d="M33 6q0-2 6-3.500 14-2.500 47 0 4 .5 4 3.500t-4 3H39q-6-1-6-3z" />
  {#if competitionId}
    <text x="59" y={50 + fontSize * 0.36} text-anchor="middle" font-size={fontSize}>
      {competitionId}
    </text>
  {:else}
    <path class="stripe" d="M39 30 79 22l.6 9L35 41zM33 47l47-9 .4 6-50 10z" />
  {/if}
</svg>

<style>
  svg {
    display: block;
    flex: 0 0 auto;
    width: var(--tail-fin-width, 3.75rem);
    height: auto;
  }

  .fin {
    fill: light-dark(var(--color-slate-700), var(--color-slate-300));
  }

  .stripe,
  text {
    fill: light-dark(var(--color-white), var(--color-slate-950));
  }

  text {
    font-family: var(--font-numeric);
    font-weight: 700;
  }

  .active .fin {
    fill: var(--color-white);
  }

  .active .stripe,
  .active text {
    fill: var(--color-blue-900);
  }
</style>
