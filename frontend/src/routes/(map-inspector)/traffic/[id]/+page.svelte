<script lang="ts">
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import { canGoBackToList, goBackToList, returnToMap } from '#lib/map-inspector-history.js';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import { getMapInspector } from '../../map-inspector';
  import { formatTrafficId } from '../../nearby/[latitude]/[longitude]/nearby-traffic';
  import TargetActions from '../../TargetActions.svelte';
  import OwnAircraftButton from './OwnAircraftButton.svelte';
  import TrafficDetails from './TrafficDetails.svelte';

  const app = getAppContext();
  const { aircraft, client, instruments, mapState, settings, traffic } = app;
  const inspector = getMapInspector();
  const trafficId = $derived(page.params.id ?? '');
  const locale = $derived(settings.current.locale ?? getLocale());

  /** The address of the target, or `null` for an ID with a type prefix such as `random:`. */
  const radioId = $derived(trafficId.includes(':') ? null : trafficId);
  const activeAircraft = $derived(
    aircraft.current?.aircraft.find(({ id }) => id === aircraft.current?.activeAircraftId),
  );
</script>

<MapSheet label={m.traffic_heading()} bind:size={inspector.size} onCoveredArea={inspector.setInset}>
  {#snippet header({ compact }: { compact: boolean })}
    <SheetHeader
      {compact}
      back={canGoBackToList() ? { label: m.traffic_back(), onclick: goBackToList } : undefined}
      onClose={returnToMap}
    >
      <h1>{formatTrafficId(trafficId)}</h1>
    </SheetHeader>
  {/snippet}
  {#snippet actions()}
    <TargetActions
      target={{ type: 'traffic', id: trafficId }}
      navigateLabel={m.navigation_traffic()}
    />
  {/snippet}
  <!-- The end of a replay also replaces the traffic. -->
  {#key `${app.modeNumber}/${trafficId}`}
    <TrafficDetails
      {ownAircraftAction}
      id={trafficId}
      {instruments}
      {locale}
      {traffic}
      units={settings.current.units}
      bind:selected={mapState.selectedTraffic}
    />
  {/key}
</MapSheet>

{#snippet ownAircraftAction()}
  {#if activeAircraft && radioId}
    <OwnAircraftButton
      marked={activeAircraft.radioIds.includes(radioId)}
      onChange={(marked) =>
        client.changeAircraft(activeAircraft.id, {
          type: marked ? 'addRadioId' : 'removeRadioId',
          radioId,
        })}
    />
  {/if}
{/snippet}

<style>
  h1 {
    flex: 1;
    min-width: 0;
    margin: 0;
    overflow: hidden;
    font: var(--text-row-label);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
