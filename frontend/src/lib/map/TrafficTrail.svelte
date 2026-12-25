<script lang="ts">
  import type { GeoJSONSource as MapLibreGeoJSONSource } from 'maplibre-gl';
  import type { ClimbAverageMethod } from '#lib/protocol/generated/ClimbAverageMethod.js';
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';
  import type { TrafficTrailMode } from '#lib/protocol/generated/TrafficTrailMode.js';
  import type { TrafficStore } from '#lib/stores/traffic.svelte.js';

  import { untrack } from 'svelte';
  import { GeoJSONSource, LineLayer } from 'svelte-maplibre-gl';

  import { COLOR_SLATE_600 } from './colors.generated';
  import { SourceUpdates } from './source-updates';
  import { hasImportantWarning, isShownWithFlight } from './traffic';
  import { targetsByDistance } from './traffic-trail';
  import { climbColor } from './trail';

  /**
   * A FLARM device sends a separate report for each target. A rebuild for each report would
   * keep the map worker busy. The trails also fade while no report arrives.
   */
  const REBUILD_INTERVAL_MILLISECONDS = 1000;
  /** The interval for a fast replay, in which the targets move farther in the same time. */
  const MIN_REBUILD_INTERVAL_MILLISECONDS = 100;

  type Props = {
    traffic: TrafficStore;
    mode: TrafficTrailMode;
    /** Without a position, no target has a trail. */
    ownship: LatLon | null;
    climbAverageMethod: ClimbAverageMethod;
    /** The ID of the target with open details. The other trails are dimmed then. */
    openId?: string;
    /** Whether the map shows the whole flight of this target and hides the other targets. */
    wholeFlight?: boolean;
    /** How many times faster than the flight a replay plays. */
    replaySpeed?: number;
  };

  let {
    traffic,
    mode,
    ownship,
    climbAverageMethod,
    openId,
    wholeFlight = false,
    replaySpeed = 1,
  }: Props = $props();

  let source: MapLibreGeoJSONSource | undefined = $state();
  let importantWarning = $derived([...traffic.current.values()].some(hasImportantWarning));
  let colored = $derived(mode === 'vario' && !importantWarning);
  let color = $derived(colored ? climbColor('vario') : COLOR_SLATE_600);

  function trails() {
    let targets =
      mode !== 'off' && ownship ? targetsByDistance(traffic.current.values(), ownship) : [];
    if (openId && wholeFlight) {
      targets = targets.filter((target) => isShownWithFlight(target, openId));
    }
    return traffic.trails.featureCollection(targets, climbAverageMethod, traffic.now(), openId);
  }

  $effect(() => {
    if (!source) return;

    let data: ReturnType<typeof trails> = { type: 'FeatureCollection', features: [] };
    let updates = new SourceUpdates(source, 'Traffic trail', () => data);
    function rebuild() {
      let previous = data;
      data = trails();
      // An update makes the map render again, also when the source stays empty.
      if (previous.features.length > 0 || data.features.length > 0) updates.rebuild();
    }
    // The nested effect keeps the queue when the details of another target open.
    $effect(() => {
      void openId;
      void wholeFlight;
      untrack(rebuild);
    });
    let interval = REBUILD_INTERVAL_MILLISECONDS / replaySpeed;
    interval = Math.max(interval, MIN_REBUILD_INTERVAL_MILLISECONDS);
    let timer = setInterval(rebuild, interval);
    return () => {
      clearInterval(timer);
      updates.stop();
    };
  });
</script>

<!-- Simplification drops whole lines that are shorter than `tolerance`. -->
<GeoJSONSource
  id="traffic-trail"
  maxzoom={24}
  tolerance={0}
  data={{ type: 'FeatureCollection', features: [] }}
  bind:source
>
  <LineLayer
    id="traffic-trail"
    beforeId="trail-halo"
    layout={{ 'line-join': 'round' }}
    paint={{ 'line-color': color, 'line-opacity': ['get', 'opacity'], 'line-width': 2 }}
  />
</GeoJSONSource>
