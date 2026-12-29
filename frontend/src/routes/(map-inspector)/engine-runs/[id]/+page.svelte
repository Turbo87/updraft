<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { canGoBackToList, goBackToList, returnToMap } from '#lib/map-inspector-history.js';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import { getMapInspector } from '../../map-inspector';
  import { formatRunPeriod } from './engine-run-format';
  import EngineRunDetails from './EngineRunDetails.svelte';

  const { settings, trail } = getAppContext();
  const inspector = getMapInspector();
  const run = $derived(inspector.engineRun);
</script>

<MapSheet label={m.engine_run_label()} onCoveredArea={inspector.setInset}>
  {#snippet header({ compact }: { compact: boolean })}
    <SheetHeader
      {compact}
      back={canGoBackToList() ? { label: m.engine_run_back(), onclick: goBackToList } : undefined}
      onClose={returnToMap}
    >
      <div class="identity">
        <h1>{m.engine_run_label()}</h1>
        {#if run}<p>{formatRunPeriod(run)}</p>{/if}
      </div>
    </SheetHeader>
  {/snippet}
  {#if run && trail.newest}
    <EngineRunDetails {run} newest={trail.newest} altitudeUnit={settings.current.units.altitude} />
  {:else}
    <p class="status">{m.engine_run_not_found()}</p>
  {/if}
</MapSheet>

<style>
  .identity {
    flex: 1;
    min-width: 0;
  }

  h1,
  p {
    margin: 0;
  }

  h1 {
    font: var(--text-row-label);
  }

  .identity p {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
    font-variant-numeric: tabular-nums;
  }

  .status {
    padding: var(--space-3) var(--space-4) var(--space-6);
    color: var(--color-text-muted);
    font: var(--text-body);
  }
</style>
