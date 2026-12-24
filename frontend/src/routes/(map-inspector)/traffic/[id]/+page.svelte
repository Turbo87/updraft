<script lang="ts">
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import { canGoBackToList, goBackToList, returnToMap } from '#lib/map-inspector-history.js';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { getMapInspector } from '../../map-inspector';
  import TargetActions from '../../TargetActions.svelte';
  import OwnAircraftButton from './OwnAircraftButton.svelte';
  import TrafficDetails from './TrafficDetails.svelte';
  import TrafficHeader from './TrafficHeader.svelte';

  const app = getAppContext();
  const { aircraft, client, mapState, settings, traffic } = app;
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
    <TrafficHeader
      id={trafficId}
      target={mapState.selectedTraffic}
      {traffic}
      {locale}
      {compact}
      onBack={canGoBackToList() ? goBackToList : undefined}
      onClose={returnToMap}
    />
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
      {client}
      {traffic}
      units={settings.current.units}
      climbAverageMethod={settings.current.climbAverageMethod}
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
