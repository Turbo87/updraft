<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import Button from '#lib/Button.svelte';
  import { calculateDistanceAndBearing } from '#lib/geographic-position.js';
  import IconButton from '#lib/IconButton.svelte';
  import { returnToMap } from '#lib/map-sheet-history.svelte.js';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import PinTargetButton from '#lib/PinTargetButton.svelte';
  import ResizableSheet from '#lib/ResizableSheet.svelte';
  import { getMapSheet } from '../../../map-sheet';
  import InspectorHeader from './InspectorHeader.svelte';
  import InspectorResults from './InspectorResults.svelte';

  const { client, instruments, settings } = getAppContext();
  const sheet = getMapSheet();

  let error = $state(false);
  let busy = $state(false);
  async function navigate() {
    if (!sheet.position) return;
    busy = true;
    error = false;
    try {
      if (await client.setNavigationTarget({ type: 'mapPosition', ...sheet.position })) {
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
    if (!sheet.position || !position) return null;
    return calculateDistanceAndBearing(position, sheet.position);
  });
</script>

<ResizableSheet
  label={m.nearby_heading()}
  bind:size={sheet.size}
  bind:scrollTop={sheet.listScrollTop}
  onCoveredArea={sheet.setInset}
  actions={sheet.position ? actions : undefined}
>
  {#snippet header({ compact }: { compact: boolean })}
    {#if sheet.position}
      <InspectorHeader
        {ownship}
        inspection={sheet.positionInspector.current}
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
  {#if sheet.position}
    <InspectorResults
      position={sheet.position}
      waypoints={sheet.inspection.waypoints}
      arrivals={sheet.arrivals.current}
      airspaces={sheet.inspection.airspaces}
      traffic={sheet.inspection.traffic}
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
  {#if sheet.position}
    <div class="action-row">
      <Button class="navigate" loading={busy} onclick={navigate}>
        <span aria-hidden="true" class="i-mdi-navigation-variant"></span>
        {m.navigation_here()}
      </Button>
      <PinTargetButton
        iconOnly
        variant="secondary"
        target={{ type: 'mapPosition', ...sheet.position }}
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
