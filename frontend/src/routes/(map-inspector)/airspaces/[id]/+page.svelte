<script lang="ts">
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import { canGoBackToList, goBackToList, returnToMap } from '#lib/map-inspector-history.svelte.js';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import ResizableSheet from '#lib/ResizableSheet.svelte';
  import { getMapInspector } from '../../map-inspector';
  import AirspaceDetails from './AirspaceDetails.svelte';
  import AirspaceHeader from './AirspaceHeader.svelte';
  import AirspaceIgnoreBar from './AirspaceIgnoreBar.svelte';
  import { OwnshipDistance } from './ownship-distance.svelte';

  const { airspace, client, instruments, mapState, qnh, settings } = getAppContext();
  const inspector = getMapInspector();
  const airspaceId = $derived(
    page.params.id && /^\d+:\d+:\d+$/.test(page.params.id) ? page.params.id : null,
  );
  const currentId = $derived(
    airspaceId !== null &&
      airspaceId.startsWith(`${airspace.current.generation}:`) &&
      airspace.current.sources.some((source) => source.type === 'active'),
  );
  const locale = $derived(settings.current.locale ?? getLocale());
  const distance = new OwnshipDistance({
    client,
    id: () => airspaceId,
    instruments: () => instruments.current,
  });
</script>

<ResizableSheet
  label={m.airspace_label()}
  bind:size={inspector.size}
  onCoveredArea={inspector.setInset}
>
  {#snippet header({ compact }: { compact: boolean })}
    <AirspaceHeader
      airspace={mapState.selectedAirspace}
      {locale}
      {compact}
      onBack={canGoBackToList() ? goBackToList : undefined}
      onClose={returnToMap}
    />
  {/snippet}
  {#snippet actions()}
    <!-- TODO: Ignore the warnings (https://github.com/Turbo87/updraft/issues/679). -->
    <AirspaceIgnoreBar disabled {locale} />
  {/snippet}
  {#if airspaceId !== null && airspace.initialized && currentId && mapState.map}
    {#key airspaceId}
      <!-- TODO: Pass the warning level (https://github.com/Turbo87/updraft/issues/679). -->
      <AirspaceDetails
        units={settings.current.units}
        instruments={instruments.current}
        qnh={qnh.current}
        horizontalDistance={distance.current}
        id={airspaceId}
        {locale}
        map={mapState.map}
        bind:airspace={mapState.selectedAirspace}
      />
    {/key}
  {:else}
    <p class="status">
      {airspaceId === null || (airspace.initialized && !currentId)
        ? m.airspace_not_found()
        : m.airspace_details_loading()}
    </p>
  {/if}
</ResizableSheet>

<style>
  .status {
    margin: 0;
    padding: var(--space-3) var(--space-4) var(--space-6);
    color: var(--color-text-muted);
    font: var(--text-body);
  }
</style>
