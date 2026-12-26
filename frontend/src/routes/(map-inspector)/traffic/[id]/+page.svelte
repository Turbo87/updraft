<script lang="ts">
  import type { BuddyColor } from '#lib/protocol/generated/BuddyColor.js';
  import type { EnteredValues } from '#lib/protocol/generated/EnteredValues.js';

  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import { canGoBackToList, goBackToList, returnToMap } from '#lib/map-inspector-history.js';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { getMapInspector } from '../../map-inspector';
  import TargetActions from '../../TargetActions.svelte';
  import TrafficDetails from './TrafficDetails.svelte';
  import TrafficHeader from './TrafficHeader.svelte';
  import { WeglideData } from './weglide-data.svelte';

  const app = getAppContext();
  const { aircraft, client, mapState, replay, settings, traffic, trafficRecords } = app;
  const inspector = getMapInspector();
  const trafficId = $derived(page.params.id ?? '');
  const locale = $derived(settings.current.locale ?? getLocale());

  /** The address of the target, or `null` for an ID with a type prefix such as `random:`. */
  const radioId = $derived(trafficId.includes(':') ? null : trafficId);
  const buddy = $derived.by(() => {
    if (!radioId) return undefined;
    return {
      radioId,
      records: trafficRecords.current,
      onChange: (color: BuddyColor | null) => client.setBuddyColor(radioId, color),
    };
  });
  const entered = $derived.by(() => {
    if (!radioId) return undefined;
    return {
      values: trafficRecords.current[radioId]?.entered,
      onSave: (values: EnteredValues) => client.setEnteredValues(radioId, values),
    };
  });
  const activeAircraft = $derived(
    aircraft.current?.aircraft.find(({ id }) => id === aircraft.current?.activeAircraftId),
  );
  const ownAircraft = $derived.by(() => {
    if (!activeAircraft || !radioId) return undefined;
    let { id, radioIds } = activeAircraft;
    return {
      marked: radioIds.includes(radioId),
      onChange: (marked: boolean) =>
        client.changeAircraft(id, { type: marked ? 'addRadioId' : 'removeRadioId', radioId }),
    };
  });

  /** WeGlide has only the flights of today, so a replay shows none of its data. */
  const weglideRadioId = $derived(settings.current.ognTraffic && !replay.current ? radioId : null);
  const weglide = new WeglideData({
    client: () => client,
    traffic: () => traffic,
    radioId: () => weglideRadioId,
    position: () => {
      let target = mapState.selectedTraffic;
      // For a moment after a replay ends, this is still the target of the replay.
      if (target?.id !== trafficId || traffic.isFromBeforeSeek(target)) return undefined;
      return target.position;
    },
  });
  $effect.pre(() => {
    mapState.flightTrack = weglide.flightTrack ?? undefined;
    return () => {
      mapState.flightTrack = undefined;
      mapState.wholeFlight = false;
    };
  });
  $effect.pre(() => {
    mapState.weglideFlight = weglide.glider?.flight ?? undefined;
    return () => (mapState.weglideFlight = undefined);
  });
</script>

<MapSheet label={m.traffic_heading()} bind:size={inspector.size} onCoveredArea={inspector.setInset}>
  {#snippet header({ compact }: { compact: boolean })}
    <TrafficHeader
      id={trafficId}
      target={mapState.selectedTraffic}
      {traffic}
      weglidePilot={weglide.glider?.pilot?.name}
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
      id={trafficId}
      {client}
      {traffic}
      units={settings.current.units}
      climbAverageMethod={settings.current.climbAverageMethod}
      {buddy}
      {entered}
      {ownAircraft}
      weglide={weglideRadioId ? weglide : undefined}
      bind:selected={mapState.selectedTraffic}
    />
  {/key}
</MapSheet>
