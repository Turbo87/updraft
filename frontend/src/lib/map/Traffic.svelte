<script lang="ts">
  import type {
    ExpressionSpecification,
    GeoJSONSource as MapLibreGeoJSONSource,
    SymbolLayerSpecification,
  } from 'maplibre-gl';
  import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
  import type { TrafficAlarmLevel } from '#lib/protocol/generated/TrafficAlarmLevel.js';
  import type { TrafficRecords } from '#lib/protocol/generated/TrafficRecords.js';
  import type { TrafficStore } from '#lib/stores/traffic.svelte.js';
  import type { TrafficLabelOptions } from './traffic';

  import { CircleLayer, GeoJSONSource, SymbolLayer } from 'svelte-maplibre-gl';

  import { FONT_REGULAR } from './basemap-style';
  import {
    COLOR_SLATE_500,
    COLOR_SLATE_600,
    COLOR_SLATE_900,
    COLOR_WHITE,
  } from './colors.generated';
  import { HIT_RADIUS_PIXELS } from './hit-radius';
  import { SourceUpdates } from './source-updates';
  import {
    ALARM_LEVEL_COLOR,
    buddyRing,
    hasImportantWarning,
    isShownWithFlight,
    OLD_TRAFFIC_LABEL,
    TRAFFIC_OPACITY,
    trafficFeatureCollection,
    trafficLabel,
    trafficSourceDiff,
  } from './traffic';

  type SymbolLayout = NonNullable<SymbolLayerSpecification['layout']>;
  type SymbolPaint = NonNullable<SymbolLayerSpecification['paint']>;

  const OGN_ATTRIBUTION =
    '<a href="https://www.glidernet.org/">Open Glider Network</a> traffic from <a href="https://www.weglide.org/live">WeGlide Live</a>';

  /** The layers of each alarm level, from bottom to top. */
  const ALARM_LEVEL_LAYERS: { alarmLevel: TrafficAlarmLevel; id: string }[] = [
    { alarmLevel: 'none', id: 'traffic' },
    { alarmLevel: 'low', id: 'traffic-low' },
    { alarmLevel: 'important', id: 'traffic-important' },
    { alarmLevel: 'urgent', id: 'traffic-urgent' },
  ];

  const IF_OLD: ExpressionSpecification = ['boolean', ['get', 'old'], false];

  const IF_STALE: ExpressionSpecification = ['boolean', ['get', 'stale'], false];

  const IF_BUDDY: ExpressionSpecification = ['!=', ['get', 'buddyColor'], null];

  /** The parts of a buddy ring from the inside to the outside, in pixels from its inner radius. */
  const BUDDY_RING_PARTS = [
    { id: 'traffic-buddy-inner-edge', offset: 0, width: 1 },
    { id: 'traffic-buddy-ring', offset: 1, width: 3 },
    { id: 'traffic-buddy-outer-edge', offset: 4, width: 1 },
  ];

  /** The ring grows with the traffic symbols. The dot of an old target has a smaller ring. */
  function buddyRingRadius(offset: number): ExpressionSpecification {
    let radius = (normal: number, old: number): ExpressionSpecification => [
      'case',
      IF_OLD,
      old + offset,
      normal + offset,
    ];
    return ['interpolate', ['linear'], ['zoom'], 6, radius(6, 4), 10, radius(14, 7)];
  }

  function symbolSize(scale: number): ExpressionSpecification {
    return ['case', ['==', ['get', 'alarmLevel'], 'none'], 0.47 * scale, 0.59 * scale];
  }

  const TRAFFIC_LAYOUT: SymbolLayout = {
    'icon-image': [
      'match',
      ['get', 'trafficType'],
      'glider',
      'updraft-sdf:glider',
      ['towPlane', 'dropPlane', 'pistonAircraft'],
      'updraft-sdf:aircraft',
      'helicopter',
      'updraft-sdf:helicopter',
      'hangGlider',
      'updraft-sdf:hang-glider',
      'paraglider',
      'updraft-sdf:paraglider',
      'jetAircraft',
      'updraft-sdf:jet',
      'balloon',
      'updraft-sdf:balloon',
      'airship',
      'updraft-sdf:airship',
      'updraft-sdf:unknown',
    ],
    'icon-size': ['interpolate', ['linear'], ['zoom'], 6, symbolSize(0.45), 10, symbolSize(1)],
    'icon-allow-overlap': true,
    'text-font': FONT_REGULAR,
    'text-size': 12,
    // The label has one line.
    'text-max-width': 100,
    'text-rotation-alignment': 'viewport',
    'text-allow-overlap': true,
    'text-offset': [0, 2],
    'text-anchor': 'top',
  };

  const TRAFFIC_PAINT: SymbolPaint = {
    'icon-color': ALARM_LEVEL_COLOR,
    'icon-opacity': TRAFFIC_OPACITY,
    'text-color': COLOR_SLATE_900,
    'text-halo-color': COLOR_WHITE,
    'text-halo-width': 1.5,
    'text-opacity': TRAFFIC_OPACITY,
    'icon-halo-color': COLOR_SLATE_900,
    'icon-halo-width': [
      'interpolate',
      ['linear'],
      ['zoom'],
      6,
      ['case', IF_STALE, 0.5, 0.75],
      8,
      ['case', IF_STALE, 0.5, 1.5],
    ],
  };

  type Props = {
    traffic: TrafficStore;
    labelOptions: TrafficLabelOptions;
    records: TrafficRecords;
    showHitAreas: boolean;
    /** The ID of the target whose whole flight the map shows. It hides the other targets. */
    flightId?: string;
  };

  let { traffic, labelOptions, records, showHitAreas, flightId }: Props = $props();

  let source: MapLibreGeoJSONSource | undefined = $state();
  let importantWarning = $derived([...traffic.current.values()].some(hasImportantWarning));
  let label = $derived(trafficLabel(importantWarning));
  let ring = $derived(buddyRing(importantWarning));

  function isShown(target: PublishedTrafficTarget): boolean {
    return flightId === undefined || isShownWithFlight(target, flightId);
  }

  $effect(() => {
    if (!source) return;

    let updates = new SourceUpdates(source, 'Traffic', () => {
      let targets = [...traffic.current.values()].filter(isShown);
      return trafficFeatureCollection(targets, labelOptions, records);
    });
    // The options contain the ownship, so they can change with each fix. The nested effect keeps
    // the queue on a change, so that a rebuild waits for the previous update.
    $effect(() => {
      void labelOptions;
      void records;
      void flightId;
      updates.rebuild();
    });
    let unsubscribe = traffic.subscribe((update) => {
      if (update.type === 'snapshot') updates.rebuild();
      else {
        let { upserts, removed } = update.value;
        let hidden = upserts.filter((target) => !isShown(target)).map(({ id }) => id);
        let shown = { upserts: upserts.filter(isShown), removed: [...removed, ...hidden] };
        updates.update(trafficSourceDiff(shown, labelOptions, records));
      }
    });
    return () => {
      unsubscribe();
      updates.stop();
    };
  });
</script>

<GeoJSONSource
  id="traffic"
  attribution={OGN_ATTRIBUTION}
  maxzoom={24}
  promoteId="id"
  data={{ type: 'FeatureCollection', features: [] }}
  bind:source
>
  <CircleLayer
    id="traffic-hit"
    paint={{ 'circle-radius': HIT_RADIUS_PIXELS, 'circle-opacity': showHitAreas ? 0.2 : 0 }}
  />

  <!--
  MapLibre has no outline for a stroke. The edges are rings beside the colored one, because a wide
  dark ring below it would show through a faded ring.
  -->
  {#each BUDDY_RING_PARTS as { id, offset, width } (id)}
    <CircleLayer
      {id}
      filter={IF_BUDDY}
      paint={{
        'circle-radius': buddyRingRadius(offset),
        'circle-opacity': 0,
        'circle-stroke-width': width,
        'circle-stroke-color': id === 'traffic-buddy-ring' ? ring.color : COLOR_SLATE_900,
        'circle-stroke-opacity': ring.opacity,
      }}
    />
  {/each}

  <CircleLayer
    id="traffic-old"
    filter={IF_OLD}
    paint={{
      'circle-radius': ['interpolate', ['linear'], ['zoom'], 6, 2.5, 10, 5],
      'circle-color': COLOR_SLATE_500,
      'circle-stroke-color': COLOR_WHITE,
      'circle-stroke-width': 1,
    }}
  />
  <SymbolLayer
    id="traffic-old-label"
    filter={IF_OLD}
    layout={{
      'text-field': OLD_TRAFFIC_LABEL,
      'text-font': FONT_REGULAR,
      'text-size': 12,
      'text-max-width': 100,
      'text-allow-overlap': true,
      'text-offset': [0, 0.7],
      'text-anchor': 'top',
    }}
    paint={{
      'text-color': COLOR_SLATE_600,
      'text-halo-color': COLOR_WHITE,
      'text-halo-width': 1.5,
    }}
  />

  <!--
  MapLibre draws the labels of a layer above all symbols of that layer. Separate layers for each
  alarm level keep a target with a warning above the labels of other targets.

  `icon-rotation-alignment` does not support data-driven styling, so we need to use a dedicated
  layer for non-rotating traffic.

  see https://github.com/maplibre/maplibre-gl-js/issues/3461
  -->

  {#each ALARM_LEVEL_LAYERS as { alarmLevel, id } (id)}
    <SymbolLayer
      id={`${id}-fixed`}
      filter={[
        'all',
        ['!', IF_OLD],
        ['==', ['get', 'alarmLevel'], alarmLevel],
        ['any', ['==', ['get', 'trafficType'], 'balloon'], ['==', ['get', 'trackDegrees'], null]],
      ]}
      layout={{
        ...TRAFFIC_LAYOUT,
        'text-field': label,
        'icon-rotation-alignment': 'viewport',
      }}
      paint={TRAFFIC_PAINT}
    />
    <SymbolLayer
      id={`${id}-directional`}
      filter={[
        'all',
        ['!', IF_OLD],
        ['==', ['get', 'alarmLevel'], alarmLevel],
        ['!=', ['get', 'trafficType'], 'balloon'],
        ['!=', ['get', 'trackDegrees'], null],
      ]}
      layout={{
        ...TRAFFIC_LAYOUT,
        'text-field': label,
        'icon-rotation-alignment': 'map',
        'icon-rotate': ['get', 'trackDegrees'],
      }}
      paint={TRAFFIC_PAINT}
    />
  {/each}
</GeoJSONSource>
