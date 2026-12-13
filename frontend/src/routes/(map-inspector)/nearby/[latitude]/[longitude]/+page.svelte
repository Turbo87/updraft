<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import Button from '#lib/Button.svelte';
  import { calculateDistanceAndBearing } from '#lib/geographic-position.js';
  import IconButton from '#lib/IconButton.svelte';
  import { returnToMap } from '#lib/map-inspector-history.svelte.js';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import PinTargetButton from '#lib/PinTargetButton.svelte';
  import ResizableSheet from '#lib/ResizableSheet.svelte';
  import { getMapInspector } from '../../../map-inspector';
  import InspectorHeader from './InspectorHeader.svelte';
  import InspectorResults from './InspectorResults.svelte';

  const { client, instruments, settings } = getAppContext();
  const inspector = getMapInspector();

  let error = $state(false);
  let busy = $state(false);
  async function navigate() {
    if (!inspector.position) return;
    busy = true;
    error = false;
    try {
      if (await client.setNavigationTarget({ type: 'mapPosition', ...inspector.position })) {
        await returnToMap();
      } else {
        error = true;
      }
    } catch {
      error = true;
    } finally {
      busy = false;
    }
  }

  const locale = $derived(settings.current.locale ?? getLocale());
  const ownship = $derived.by(() => {
    let position = instruments.current.gps?.position;
    if (!inspector.position || !position) return null;
    return calculateDistanceAndBearing(position, inspector.position);
  });
</script>

<ResizableSheet
  label={m.nearby_heading()}
  bind:size={inspector.size}
  bind:scrollTop={inspector.listScrollTop}
  onCoveredArea={inspector.setInset}
  actions={inspector.position ? actions : undefined}
>
  {#snippet header({ compact }: { compact: boolean })}
    {#if inspector.position}
      <InspectorHeader
        {ownship}
        inspection={inspector.positionInspector.current}
        units={settings.current.units}
        {compact}
        onClose={returnToMap}
      />
    {:else}
      <div class="invalid-header">
        <IconButton
          icon="i-mdi-close"
          label={m.back_to_map()}
          variant="plain"
          onclick={returnToMap}
        />
      </div>
    {/if}
  {/snippet}
  {#if inspector.position}
    <InspectorResults
      position={inspector.position}
      waypoints={inspector.inspection.waypoints}
      arrivals={inspector.arrivals.current}
      airspaces={inspector.inspection.airspaces}
      traffic={inspector.inspection.traffic}
      {locale}
      ownship={instruments.current.gps}
      units={settings.current.units}
      climbAverageMethod={settings.current.climbAverageMethod}
    />
  {:else}
    <p class="invalid" role="alert">{m.invalid_inspection()}</p>
  {/if}
</ResizableSheet>

{#snippet actions()}
  {#if error}<p class="error" role="alert">{m.navigation_failed()}</p>{/if}
  {#if inspector.position}
    <div class="action-row">
      <Button class="navigate" loading={busy} onclick={navigate}>
        <span aria-hidden="true" class="i-mdi-navigation-variant"></span>
        {m.navigation_here()}
      </Button>
      <PinTargetButton
        iconOnly
        variant="secondary"
        target={{ type: 'mapPosition', ...inspector.position }}
      />
    </div>
  {/if}
{/snippet}

<style>
  .invalid-header {
    display: flex;
    justify-content: flex-end;
    padding: 0 var(--space-2) var(--space-2);
  }

  .invalid {
    margin: 0;
    padding: var(--space-5) var(--space-4);
    font: var(--text-body);
  }

  .error {
    margin: 0 0 var(--space-2);
    color: var(--color-error-text);
    font: var(--text-caption);
  }

  .action-row {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  .action-row :global(.navigate) {
    flex: 1;
  }
</style>
