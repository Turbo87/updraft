<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { calculateDistanceAndBearing } from '#lib/geographic-position.js';
  import { returnToMap } from '#lib/map-inspector-history.js';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import { areasAt } from '#lib/task/areas.js';
  import { getMapInspector } from '../../../map-inspector';
  import TargetActions from '../../../TargetActions.svelte';
  import InspectorHeader from './InspectorHeader.svelte';
  import InspectorResults from './InspectorResults.svelte';

  const { instruments, navigation, settings, traffic, trafficRecords, trail } = getAppContext();
  const inspector = getMapInspector();

  const locale = $derived(settings.current.locale ?? getLocale());
  const ownship = $derived.by(() => {
    let position = instruments.current.gps?.position;
    if (!inspector.position || !position) return null;
    return calculateDistanceAndBearing(position, inspector.position);
  });
</script>

<MapSheet
  label={m.nearby_heading()}
  bind:size={inspector.size}
  bind:scrollTop={inspector.listScrollTop}
  bind:expandedHeaderHeight={inspector.listExpandedHeaderHeight}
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
      <SheetHeader {compact} onClose={returnToMap} />
    {/if}
  {/snippet}
  {#if inspector.position}
    <InspectorResults
      position={inspector.position}
      task={navigation.task}
      areas={areasAt(navigation.task, inspector.position)}
      engineRuns={inspector.inspection.engineRuns}
      now={trail.newest?.unixMilliseconds ?? 0}
      waypoints={inspector.inspection.waypoints}
      arrivals={inspector.arrivals.current}
      airspaces={inspector.inspection.airspaces}
      traffic={inspector.inspection.traffic}
      trafficStore={traffic}
      trafficRecords={trafficRecords.current}
      {locale}
      ownship={instruments.current.gps}
      units={settings.current.units}
      climbAverageMethod={settings.current.climbAverageMethod}
    />
  {:else}
    <p class="invalid" role="alert">{m.invalid_inspection()}</p>
  {/if}
</MapSheet>

{#snippet actions()}
  {#if inspector.position}
    <TargetActions
      target={{ type: 'mapPosition', ...inspector.position }}
      navigateLabel={m.navigation_here()}
    />
  {/if}
{/snippet}

<style>
  .invalid {
    margin: 0;
    padding: var(--space-5) var(--space-4);
    font: var(--text-body);
  }
</style>
