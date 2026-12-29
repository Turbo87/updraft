<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { formatRunPeriod } from '#lib/engine-run-format.js';
  import { canGoBackToList, goBackToList, returnToMap } from '#lib/map-inspector-history.js';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import { getMapInspector } from '../../map-inspector';
  import EngineRunDetails from './EngineRunDetails.svelte';
  import EngineRunRemoveBar from './EngineRunRemoveBar.svelte';

  const { client, settings, trail } = getAppContext();
  const inspector = getMapInspector();
  const run = $derived(inspector.engineRun);
  const removable = $derived(run !== undefined && !run.isSelfLaunch);
  const removed = $derived(run !== undefined && trail.removedEngineRuns.includes(run.start));

  function setRemoved(removed: boolean) {
    if (!run) return;
    client
      .setEngineRunRemoved(run.start, removed)
      .catch((error) => console.warn('Could not change the engine run', error));
  }
</script>

{#snippet removeBar()}
  <EngineRunRemoveBar {removed} onChange={setRemoved} />
{/snippet}

<MapSheet
  label={m.engine_run_label()}
  actions={removable ? removeBar : undefined}
  onCoveredArea={inspector.setInset}
>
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
    {#if removable}
      <p class="hint">{removed ? m.engine_run_removed_hint() : m.engine_run_remove_hint()}</p>
    {/if}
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

  .identity p,
  .hint {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
    font-variant-numeric: tabular-nums;
  }

  .hint {
    padding: 0 var(--space-4) var(--space-4);
  }

  .status {
    padding: var(--space-3) var(--space-4) var(--space-6);
    color: var(--color-text-muted);
    font: var(--text-body);
  }
</style>
