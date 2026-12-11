<script lang="ts">
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import Card from '#lib/Card.svelte';
  import IconButton from '#lib/IconButton.svelte';
  import { canGoBackToList, goBackToList, returnToMap } from '#lib/map-sheet-history.svelte.js';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import ResizableSheet from '#lib/ResizableSheet.svelte';
  import { getMapSheet } from '../../map-sheet';
  import AirspaceDetails from './AirspaceDetails.svelte';

  const { airspace, mapState, settings } = getAppContext();
  const sheet = getMapSheet();
  const airspaceId = $derived(
    page.params.id && /^\d+:\d+:\d+$/.test(page.params.id) ? page.params.id : null,
  );
  const currentId = $derived(
    airspaceId !== null &&
      airspaceId.startsWith(`${airspace.current.generation}:`) &&
      airspace.current.sources.some((source) => source.type === 'active'),
  );
  const locale = $derived(settings.current.locale ?? getLocale());
</script>

<ResizableSheet label={m.airspace_label()} bind:size={sheet.size} onCoveredArea={sheet.setInset}>
  {#snippet header()}
    <header>
      {#if canGoBackToList()}
        <IconButton
          icon="i-mdi-arrow-left"
          label={m.airspace_back()}
          variant="plain"
          onclick={goBackToList}
        />
      {/if}
      <h1>
        {mapState.selectedAirspace
          ? (mapState.selectedAirspace.properties.name ?? m.unnamed_airspace())
          : m.airspace_label()}
      </h1>
      <IconButton
        icon="i-mdi-close"
        label={m.back_to_map()}
        variant="plain"
        onclick={returnToMap}
      />
    </header>
  {/snippet}
  <div class="content">
    {#if airspaceId !== null && airspace.initialized && currentId && mapState.map}
      {#key airspaceId}
        <AirspaceDetails
          altitudeUnit={settings.current.units.altitude}
          id={airspaceId}
          {locale}
          map={mapState.map}
          bind:airspace={mapState.selectedAirspace}
        />
      {/key}
    {:else}
      <div class="message">
        <Card>
          <p class="empty-state">
            {airspaceId === null || (airspace.initialized && !currentId)
              ? m.airspace_not_found()
              : m.airspace_details_loading()}
          </p>
        </Card>
      </div>
    {/if}
  </div>
</ResizableSheet>

<style>
  header {
    display: flex;
    align-items: center;
    padding: 0 var(--space-2) var(--space-2);
  }

  h1 {
    flex: 1;
    min-width: 0;
    margin: 0 var(--space-2);
    overflow: hidden;
    font: var(--text-row-label);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* The cards have the color of the sheet. */
  .content {
    min-height: 100%;
    background: var(--color-screen-surface-sunken);
  }

  .message {
    padding: var(--space-4) var(--space-5);
  }

  .empty-state {
    margin: 0;
    padding: var(--space-5);
    color: var(--color-text-muted);
    font: var(--text-body);
  }
</style>
