<script lang="ts">
  import type { Position } from 'geojson';
  import type { GeoJSONSourceSpecification } from 'maplibre-gl';

  import { CircleLayer, GeoJSONSource } from 'svelte-maplibre-gl';

  import { MIN_WAYPOINT_ZOOM } from '#lib/waypoints.js';
  import { HIT_RADIUS_PIXELS } from './hit-radius';
  import WaypointLayers from './WaypointLayers.svelte';

  type Props = {
    data: GeoJSONSourceSpecification['data'];
    showHitAreas: boolean;
    showLandables?: boolean;
    /** See `WaypointLayers`. */
    unlabeledPlaces?: Position[];
    beforeId: string;
  };

  let { data, showHitAreas, showLandables = true, unlabeledPlaces, beforeId }: Props = $props();
</script>

<GeoJSONSource id="waypoints" {data}>
  <CircleLayer
    id="waypoint-hit"
    {beforeId}
    minzoom={MIN_WAYPOINT_ZOOM}
    paint={{ 'circle-radius': HIT_RADIUS_PIXELS, 'circle-opacity': showHitAreas ? 0.2 : 0 }}
  />
  <WaypointLayers {showLandables} {unlabeledPlaces} {beforeId} />
</GeoJSONSource>
