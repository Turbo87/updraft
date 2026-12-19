<script lang="ts">
  import type { GeoJSONSource as MapLibreGeoJSONSource } from 'maplibre-gl';
  import type { ClimbAverageMethod } from '#lib/protocol/generated/ClimbAverageMethod.js';
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';
  import type { RelativeAltitudeDistance } from '#lib/protocol/generated/RelativeAltitudeDistance.js';
  import type { TrafficTrailMode } from '#lib/protocol/generated/TrafficTrailMode.js';
  import type { TrafficStore } from '#lib/stores/traffic.svelte.js';

  import { untrack } from 'svelte';
  import { GeoJSONSource, LineLayer } from 'svelte-maplibre-gl';

  import { COLOR_SLATE_600 } from './colors.generated';
  import { SourceUpdates } from './source-updates';
  import { hasImportantWarning } from './traffic';
  import { nearestTargets } from './traffic-trail';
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
    ownship: LatLon | null;
    /** Only targets closer to the ownship than this distance have a trail. */
    distance: RelativeAltitudeDistance;
    climbAverageMethod: ClimbAverageMethod;
    /** How many times faster than the flight a replay plays. */
    replaySpeed?: number;
  };

  let { traffic, mode, ownship, distance, climbAverageMethod, replaySpeed = 1 }: Props = $props();

  let source: MapLibreGeoJSONSource | undefined = $state();
  let importantWarning = $derived([...traffic.current.values()].some(hasImportantWarning));
  let colored = $derived(mode === 'vario' && !importantWarning);
  let color = $derived(colored ? climbColor('vario') : COLOR_SLATE_600);

  function trails() {
    let targets =
      mode !== 'off' && ownship ? nearestTargets(traffic.current.values(), ownship, distance) : [];
    return traffic.trails.featureCollection(targets, climbAverageMethod, traffic.now());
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
    untrack(rebuild);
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
