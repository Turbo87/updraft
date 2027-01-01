import type { FeatureCollection, LineString, Point, Position } from 'geojson';
import type { GeoJSONSource, GeoJSONSourceSpecification, Map as MapLibreMap } from 'maplibre-gl';
import type { UpdraftClient } from '#lib/client/index.js';
import type { AirspaceStatus } from '#lib/protocol/generated/AirspaceStatus.js';
import type { BuddyColor } from '#lib/protocol/generated/BuddyColor.js';
import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments.js';
import type { Navigation } from '#lib/protocol/generated/Navigation.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';
import type { TrafficAlarmLevel } from '#lib/protocol/generated/TrafficAlarmLevel.js';
import type { TrailColorMode } from '#lib/protocol/generated/TrailColorMode.js';

import { addProtocol, ErrorEvent, removeProtocol } from 'maplibre-gl';
import { afterEach, describe, expect, it, onTestFinished, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { MUTED_BUDDY_COLORS } from '#lib/buddy-colors.js';
import { FakeClient } from '#lib/client/fake.js';
import { engineRunFixture } from '#lib/engine-run.fixture.js';
import { waypointNavigation } from '#lib/flight-view/navigation.fixture.js';
import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { instrumentsFixture } from '#lib/instruments.fixture.js';
import { setPaddingInPlace } from '#lib/map-padding.js';
import { MapState } from '#lib/map-state.svelte.js';
import { metricUnits, settingsFixture } from '#lib/settings.fixture.js';
import { EMPTY_DERIVED_INSTRUMENTS } from '#lib/stores/instruments.svelte.js';
import { SettingsStore } from '#lib/stores/settings.svelte.js';
import { TrafficStore } from '#lib/stores/traffic.svelte.js';
import { TrailStore } from '#lib/stores/trail.svelte.js';
import { publishedTaskFixture, taskValuesFixture } from '#lib/task/task.fixture.js';
import { AAT_RULES, AAT_ZONES, RACING_ZONES } from '#lib/task/zones.fixture.js';
import { trafficRecord, trafficTarget } from '#lib/traffic.fixture.js';
import { weglideFlight, weglideTrackPoint } from '#lib/weglide.fixture.js';
import { AIRSPACE_BROWSER_FIXTURE } from './airspace.fixture';
import {
  COLOR_EMERALD_300,
  COLOR_FUCHSIA_900,
  COLOR_FUCHSIA_950,
  COLOR_INDIGO_700,
  COLOR_ORANGE_500,
  COLOR_RED_400,
  COLOR_RED_600,
  COLOR_SLATE_600,
  COLOR_WHITE,
} from './colors.generated';
import { deadReckon, groundMotion } from './dead-reckoning';
import { FlightTrack } from './flight-track.svelte';
import { useFakeFrames } from './frames.fixture';
import { drawnDistanceCircles, MAP_WAIT_TIMEOUT, mapProps } from './map.fixture';
import MapComponent from './Map.svelte';
import { OwnshipLayer } from './ownship-layer';
import { routeInFlight } from './route-in-flight';
import { zoneFeatures } from './task-zones';
import { trafficFeatureCollection } from './traffic';
import { pixelsPerMeter, trailColor, trailTranslate } from './trail';

const instruments = instrumentsFixture();

const positionInstruments = {
  ...instrumentsFixture(),
  gps: {
    position: { latitudeDegrees: 50.824, longitudeDegrees: 6.187 },
    altitudeMeters: 410,
    groundSpeedMetersPerSecond: 31,
    trackDegrees: 90,
    turnRateDegreesPerSecond: null,
    fixTime: null,
    stale: true,
  },
};

const movingInstruments = {
  ...positionInstruments,
  gps: {
    ...positionInstruments.gps,
    groundSpeedMetersPerSecond: 30,
    trackDegrees: 90,
    turnRateDegreesPerSecond: 20,
    stale: false,
  },
};

afterEach(() => {
  removeProtocol('failing');
  vi.useRealTimers();
  vi.restoreAllMocks();
});

/** The center of the dead-reckoned ownship after `seconds`, as longitude and latitude. */
function reckonedCenter(seconds: number): [number, number] {
  let { gps } = movingInstruments;
  let motion = groundMotion(gps);
  if (!motion) throw new Error('The moving fixture has no ground motion');
  let { position } = deadReckon(gps.position, motion, seconds);
  return [position.longitudeDegrees, position.latitudeDegrees];
}

/** Renders the map first, because MapLibre applies the next step of a camera animation then. */
function expectCenter(map: MapLibreMap, center: [number, number]) {
  map.redraw();
  let [longitude, latitude] = map.getCenter().toArray();
  expect(longitude).toBeCloseTo(center[0], 9);
  expect(latitude).toBeCloseTo(center[1], 9);
}

async function renderLoadedMap(
  instruments = instrumentsFixture(),
  traffic = new TrafficStore(),
  client?: UpdraftClient,
) {
  let mapState = new MapState();
  let props = { ...mapProps(mapState), instruments, traffic, client };
  let view = await render(MapComponent, props);
  await vi.waitFor(() => {
    expect(mapState.map?.loaded()).toBe(true);
    expect(mapState.map?.hasImage('updraft-sdf:glider')).toBe(true);
  }, MAP_WAIT_TIMEOUT);
  return { map: mapState.map!, mapState, view };
}

async function renderMap(
  airspace: AirspaceStatus,
  traffic = new TrafficStore(),
  testAirspaceData: GeoJSONSourceSpecification['data'] = AIRSPACE_BROWSER_FIXTURE,
): Promise<MapLibreMap> {
  let mapState = new MapState();
  await render(MapComponent, {
    ...mapProps(mapState),
    instruments,
    traffic,
    airspace,
    testAirspaceData,
  });

  await vi.waitFor(() => {
    expect(mapState.map).toBeDefined();
  }, MAP_WAIT_TIMEOUT);
  return mapState.map!;
}

function airspaceStyle(map: MapLibreMap) {
  let style = map.getStyle();
  let source = style.sources.airspace;
  if (!source || source.type !== 'geojson') throw new Error('Airspace source is not GeoJSON');

  let layers = style.layers
    .filter((layer) => 'source' in layer && layer.source === 'airspace')
    .map((layer) => ({
      id: layer.id,
      type: layer.type,
      source: 'source' in layer ? layer.source : undefined,
      paint: 'paint' in layer ? layer.paint : undefined,
      filter: 'filter' in layer ? layer.filter : undefined,
      layout: layer.layout,
    }));

  return {
    source: { type: source.type, maxzoom: source.maxzoom },
    layers,
  };
}

it.each([
  { generation: 0, sources: [] } satisfies AirspaceStatus,
  {
    generation: 0,
    sources: [{ type: 'unavailable', sourceName: 'broken.txt', error: 'parseFailed' }],
  } satisfies AirspaceStatus,
])('does not add airspace map data for the $type state', async (airspace) => {
  let map = await renderMap(airspace);

  expect(map.getSource('airspace')).toBeUndefined();
  expect(map.getLayer('airspace-inner-band')).toBeUndefined();
  expect(map.getLayer('airspace-outline')).toBeUndefined();
});

it('adds the airspace source and styled layers for the active state', async () => {
  let consoleError = vi.spyOn(console, 'error').mockImplementation(() => {});
  let map = await renderMap({
    generation: 3,
    sources: [{ type: 'active', sourceName: 'rheinland.txt', airspaceCount: 2 }],
  });

  await vi.waitFor(() => {
    expect(map.getSource('airspace')).toBeDefined();
    expect(map.getLayer('airspace-inner-band')).toBeDefined();
    expect(map.getLayer('airspace-outline')).toBeDefined();
  }, MAP_WAIT_TIMEOUT);
  expect(
    map
      .getStyle()
      .layers.filter((layer) => 'source' in layer && layer.source === 'airspace')
      .map(({ id }) => id),
  ).toEqual(['airspace-inner-band', 'airspace-outline']);
  expect(airspaceStyle(map)).toMatchSnapshot();
  expect(consoleError).not.toHaveBeenCalled();
});

it.each([5, 6, 6.5, 7, 7.5, 8, 9])(
  'scales inner airspace bands at zoom %s without filling interiors',
  async (zoom) => {
    let map = await renderMap(
      {
        generation: 3,
        sources: [{ type: 'active', sourceName: 'rheinland.txt', airspaceCount: 2 }],
      },
      new TrafficStore(),
      {
        ...AIRSPACE_BROWSER_FIXTURE,
        features: AIRSPACE_BROWSER_FIXTURE.features.map((feature) =>
          feature.id === '1:0:1'
            ? { ...feature, properties: { ...feature.properties, type: 21 } }
            : feature,
        ),
      },
    );
    map.jumpTo({ zoom });

    await vi.waitFor(() => {
      let bands = map
        .queryRenderedFeatures()
        .filter(({ layer }) => layer.id === 'airspace-inner-band');
      expect(bands).toHaveLength(2);
      for (let { id, layer } of bands) {
        let fullWidth = id === '1:0:1' ? 10 : 7;
        let width = Math.max(0, Math.min(fullWidth, ((zoom - 6) / 2) * fullWidth));
        if (layer.type !== 'line') throw new Error('Airspace band is not a line');
        expect(layer.paint?.['line-width']).toBe(width);
        expect(layer.paint?.['line-offset']).toBe(width / 2);
        expect(layer.paint?.['line-opacity']).toBe(id === '1:0:1' ? 0.25 : 0.2);
      }
      expect(
        map
          .getStyle()
          .layers.filter((layer) => layer.type === 'fill' && layer.source === 'airspace')
          .map(({ id }) => id),
      ).toEqual([]);
    }, MAP_WAIT_TIMEOUT);
  },
);

it.each([
  { type: 0, icaoClass: 0, color: [20, 71, 230], bands: ['airspace-inner-band'] },
  { type: 0, icaoClass: 1, color: [20, 71, 230], bands: ['airspace-inner-band'] },
  { type: 0, icaoClass: 2, color: [20, 71, 230], bands: ['airspace-inner-band'] },
  { type: 0, icaoClass: 3, color: [20, 71, 230], bands: ['airspace-inner-band'] },
  { type: 0, icaoClass: 4, color: [20, 71, 230], bands: [] },
  ...[1, 2, 3, 29].map((type) => ({
    type,
    icaoClass: 8,
    color: [193, 0, 7],
    bands: ['airspace-inner-band'],
    dash: [4, 3],
  })),
  { type: 4, icaoClass: 3, color: [20, 71, 230], bands: ['airspace-inner-band'], dash: [4, 3] },
  { type: 5, icaoClass: 8, color: [49, 65, 88], bands: [], dash: [4, 3, 1, 3] },
  ...[6, 13, 23, 24].map((type) => ({
    type,
    icaoClass: 8,
    color: [20, 71, 230],
    bands: ['airspace-inner-band'],
    dash: [3, 3],
  })),
  ...[10, 11].map((type) => ({
    type,
    icaoClass: 8,
    color: [0, 130, 54],
    bands: [],
    width: 1.5,
  })),
  { type: 33, icaoClass: 8, color: [0, 130, 54], bands: [], width: 1.5, dash: [0, 3] },
  { type: 19, icaoClass: 8, color: [0, 130, 54], bands: ['airspace-inner-band'] },
  { type: 21, icaoClass: 8, color: [208, 135, 0], bands: ['airspace-inner-band'], opacity: 0.8 },
  ...[3, 8].map((icaoClass) => ({
    type: 25,
    icaoClass,
    color: [69, 85, 108],
    bands: ['airspace-inner-band'],
    dash: [0, 3],
  })),
  ...[1, 19].map((type) => ({
    type,
    icaoClass: 2,
    color: type === 1 ? [193, 0, 7] : [0, 130, 54],
    bands: ['airspace-inner-band'],
    ...(type === 1 && { dash: [4, 3] }),
  })),
  { type: 99, icaoClass: 8, color: [20, 71, 230], bands: [] },
])('renders airspace boundaries for type $type and class $icaoClass', async (scenario) => {
  let { type, icaoClass, color, bands } = scenario;
  let fixture = AIRSPACE_BROWSER_FIXTURE.features[0];
  let map = await renderMap(
    { generation: 1, sources: [{ type: 'active', sourceName: 'airspace.txt', airspaceCount: 1 }] },
    new TrafficStore(),
    {
      type: 'FeatureCollection',
      features: [{ ...fixture, properties: { ...fixture.properties, type, icaoClass } }],
    },
  );

  await vi.waitFor(() => {
    let features = map.queryRenderedFeatures().filter(({ source }) => source === 'airspace');
    let lines = features.filter(({ layer }) => layer.type === 'line');
    let boundaries = lines.filter(({ layer }) => !layer.id.endsWith('-band'));
    expect(boundaries).toHaveLength(1);
    let boundary = boundaries[0].layer;
    if (boundary.type !== 'line') throw new Error('Airspace boundary is not a line');
    expect(boundary.paint?.['line-color']).toMatchObject({
      r: color[0] / 255,
      g: color[1] / 255,
      b: color[2] / 255,
    });
    let dash = 'dash' in scenario ? scenario.dash : [1, 0];
    expect(boundary.paint?.['line-dasharray']).toEqual({ from: dash, to: dash });
    expect(boundary.layout?.['line-cap']).toBe(type === 33 || type === 25 ? 'round' : 'butt');
    expect(boundary.paint?.['line-width']).toBe('width' in scenario ? scenario.width : 2);
    expect(boundary.paint?.['line-opacity']).toBe('opacity' in scenario ? scenario.opacity : 1);
    expect(
      lines.filter(({ layer }) => layer.id.endsWith('-band')).map(({ layer }) => layer.id),
    ).toEqual(bands);
    if (type === 25) {
      let band = lines.find(({ layer }) => layer.id === 'airspace-inner-band')?.layer;
      if (band?.type !== 'line') throw new Error('Military airspace band is not available');
      expect(band.paint?.['line-color']).toMatchObject({ r: 69 / 255, g: 85 / 255, b: 108 / 255 });
      expect(band.paint?.['line-opacity']).toBe(0.2);
    }
  }, MAP_WAIT_TIMEOUT);
});

it('highlights the selected airspace and dims the others', async () => {
  let consoleError = vi.spyOn(console, 'error').mockImplementation(() => {});
  let mapState = new MapState();
  await render(MapComponent, {
    ...mapProps(mapState),
    airspace: {
      generation: 1,
      sources: [{ type: 'active', sourceName: 'browser-fixture.txt', airspaceCount: 2 }],
    },
    testAirspaceData: AIRSPACE_BROWSER_FIXTURE,
  });
  await vi.waitFor(() => {
    expect(mapState.map?.getLayer('airspace-outline')).toBeDefined();
    expect(mapState.map?.loaded()).toBe(true);
  }, MAP_WAIT_TIMEOUT);
  let map = mapState.map!;
  let sourceChanges = 0;
  map.on('sourcedata', ({ sourceId, sourceDataType, tile }) => {
    if (sourceId === 'airspace' && (sourceDataType === 'content' || tile)) sourceChanges += 1;
  });
  /** Returns the opacity of a layer at the map zoom. */
  let opacity = (id: string) => {
    let [feature] = map.queryRenderedFeatures({ layers: [id] });
    return feature?.layer.type === 'line' && feature.layer.paint?.['line-layer-opacity'];
  };
  let opacities = () => ['airspace-inner-band', 'airspace-outline'].map(opacity);
  let drawn = () =>
    new Set(
      map
        .queryRenderedFeatures()
        .filter(({ source }) => source === 'selected-airspace')
        .map(({ layer, properties }) => `${layer.id} ${properties.id}`),
    );
  expect(opacities()).toEqual([1, 1]);

  mapState.selectedAirspace = AIRSPACE_BROWSER_FIXTURE.features[0];
  await vi.waitFor(() => {
    expect(drawn()).toEqual(
      new Set([
        'selected-airspace-outline 1:0:0',
        'selected-airspace-halo 1:0:0',
        'selected-airspace-fill 1:0:0',
      ]),
    );
    expect(opacities()).toEqual([0.3, 0.3]);
  }, MAP_WAIT_TIMEOUT);
  let [highlight] = map.queryRenderedFeatures({ layers: ['selected-airspace-fill'] });
  if (highlight.layer.type !== 'fill') throw new Error('Airspace highlight is not a fill');
  expect(highlight.layer.paint?.['fill-color']).toMatchObject({
    r: 231 / 255,
    g: 0,
    b: 11 / 255,
  });
  let layers = map.getStyle().layers.map(({ id }) => id);
  expect(layers.slice(layers.indexOf('airspace-inner-band'), layers.indexOf('trail') + 1)).toEqual([
    'airspace-inner-band',
    'airspace-outline',
    'selected-airspace-fill',
    'selected-airspace-halo',
    'selected-airspace-outline',
    'task-anchor',
    'navigation-anchor',
    'flight-marks-anchor',
    'selected-traffic-line-halo',
    'selected-traffic-line',
    'traffic-trail',
    'trail-halo',
    'trail',
  ]);

  mapState.selectedAirspace = undefined;
  await vi.waitFor(() => {
    expect(opacities()).toEqual([1, 1]);
    expect(map.getSource('selected-airspace')).toBeUndefined();
    expect(map.loaded()).toBe(true);
  }, MAP_WAIT_TIMEOUT);
  expect(sourceChanges).toBe(0);
  expect(consoleError).not.toHaveBeenCalled();
});

it('makes the airspace outlines thinner and paler when the map zooms out', async () => {
  let mapState = new MapState();
  await render(MapComponent, {
    ...mapProps(mapState),
    airspace: {
      generation: 1,
      sources: [{ type: 'active', sourceName: 'browser-fixture.txt', airspaceCount: 2 }],
    },
    testAirspaceData: AIRSPACE_BROWSER_FIXTURE,
  });
  await vi.waitFor(
    () => expect(mapState.map?.getLayer('airspace-outline')).toBeDefined(),
    MAP_WAIT_TIMEOUT,
  );
  let map = mapState.map!;
  /** Returns the width and the opacity of the first outline. */
  let outline = () => {
    let [feature] = map.queryRenderedFeatures({ layers: ['airspace-outline'] });
    if (feature?.layer.type !== 'line') return undefined;
    let { paint } = feature.layer;
    return [paint?.['line-width'], paint?.['line-layer-opacity']];
  };

  for (let [zoom, width, opacity] of [
    [6, 2, 1],
    [5, 1.4, 0.7],
    [4, 0.8, 0.4],
  ]) {
    map.jumpTo({ zoom });
    await vi.waitFor(
      () => expect(outline()).toEqual([expect.closeTo(width), expect.closeTo(opacity)]),
      MAP_WAIT_TIMEOUT,
    );
  }
});

it('updates the relative altitude of traffic when only the ownship changes', async () => {
  let traffic = new TrafficStore();
  let target = trafficTarget('000001', { altitudeMslMeters: 500 });
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
  let { map, view } = await renderLoadedMap(positionInstruments, traffic);

  async function expectAltitude(altitude: string) {
    await vi.waitFor(async () => {
      let data = await map.getSource<GeoJSONSource>('traffic')?.getData();
      expect(data).toMatchObject({ features: [{ properties: { altitude } }] });
    }, MAP_WAIT_TIMEOUT);
  }
  async function updateGps(gps: Partial<GpsInstruments>) {
    let instruments = { ...positionInstruments, gps: { ...positionInstruments.gps, ...gps } };
    await view.rerender({ instruments });
  }

  await expectAltitude('+90 m');
  await updateGps({ altitudeMeters: 450 });
  await expectAltitude('+50 m');
  await updateGps({ position: { latitudeDegrees: 51.824, longitudeDegrees: 6.187 } });
  await expectAltitude('500 m');
  await updateGps({ altitudeMeters: 450, stale: true });
  await expectAltitude('+50 m');
  await updateGps({ altitudeMeters: null });
  await expectAltitude('500 m');
});

/** The evaluated `text-field` of a rendered feature. MapLibre does not export its type. */
type FormattedText = { sections: { text: string; textColor: object | null }[] };

/** Returns the rendered traffic symbols from top to bottom. */
function renderedSymbols(map: MapLibreMap) {
  let features = map.queryRenderedFeatures();
  return features.filter(({ source, layer }) => source === 'traffic' && layer.type === 'symbol');
}

/** Returns the evaluated layout of a rendered traffic symbol and its label. */
function renderedLayout(map: MapLibreMap, id: string) {
  let layout = renderedSymbols(map).find((feature) => feature.id === id)?.layer.layout;
  return layout as { 'text-field': FormattedText; 'icon-size': number } | undefined;
}

/** Returns the text and the color of each part of a rendered traffic label. */
function renderedLabel(map: MapLibreMap, id: string) {
  let { sections } = renderedLayout(map, id)!['text-field'];
  return sections
    .filter(({ text }) => text)
    .map(({ text, textColor }) => (textColor ? [text, textColor.toString()] : [text]));
}

const CLIMB_GREY = 'rgba(69,85,108,1)';
const CLIMB_WITHOUT_COLOR = 'rgba(15,23,43,1)';

function climbingTarget(
  id: string,
  smoothed20s: number,
  overrides: Partial<PublishedTrafficTarget> = {},
) {
  return trafficTarget(id, {
    position: positionInstruments.gps.position,
    altitudeMslMeters: 700,
    identity: { competitionId: 'AB' },
    climb: { average20s: 0, average30s: 0, normalizedEma: 0, smoothed20s },
    ...overrides,
  });
}

it('adds the altitude and the climb to the traffic label as the zoom increases', async () => {
  let traffic = new TrafficStore();
  let targets = [climbingTarget('000001', 0.2)];
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: targets } });
  let { map } = await renderLoadedMap(positionInstruments, traffic);

  for (let [zoom, label] of [
    [7.9, []],
    [8, [['AB']]],
    [9, [['AB'], ['  +290 m']]],
    [10, [['AB'], ['  +290 m'], ['  +0.2', CLIMB_GREY]]],
  ] as const) {
    map.jumpTo({ zoom });
    await vi.waitFor(() => expect(renderedLabel(map, '000001')).toEqual(label), MAP_WAIT_TIMEOUT);
  }
});

it.each([
  ['important', rgba(COLOR_ORANGE_500)],
  ['urgent', rgba(COLOR_RED_600)],
] as const)(
  'shows the complete label of a target with an %s warning in the warning color at every zoom level',
  async (alarmLevel, color) => {
    let traffic = new TrafficStore();
    let targets = [climbingTarget('000001', 5, { alarmLevel }), climbingTarget('000002', 5)];
    traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: targets } });
    let { map } = await renderLoadedMap(positionInstruments, traffic);
    map.jumpTo({ zoom: 6 });

    await vi.waitFor(() => {
      expect(renderedLabel(map, '000001')).toEqual([
        ['AB', color],
        ['  +290 m', color],
        ['  +5.0', color],
      ]);
      expect(renderedLabel(map, '000002')).toEqual([]);
    }, MAP_WAIT_TIMEOUT);
  },
);

it('shows a larger symbol for traffic with a warning', async () => {
  let traffic = new TrafficStore();
  let levels: TrafficAlarmLevel[] = ['none', 'low', 'important', 'urgent'];
  let targets = levels.map((alarmLevel) => climbingTarget(alarmLevel, 0, { alarmLevel }));
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: targets } });
  let { map } = await renderLoadedMap(positionInstruments, traffic);

  for (let [zoom, normal, warned] of [
    [6, 0.2115, 0.2655],
    [10, 0.47, 0.59],
    [14, 0.47, 0.59],
  ] as const) {
    map.jumpTo({ zoom });
    await vi.waitFor(() => {
      let sizes = targets.map(({ id }) => renderedLayout(map, id)?.['icon-size']);
      expect(sizes).toEqual([normal, warned, warned, warned].map((size) => expect.closeTo(size)));
    }, MAP_WAIT_TIMEOUT);
  }
});

it('draws traffic with a higher warning level above other traffic', async () => {
  let traffic = new TrafficStore();
  let targets = [
    climbingTarget('urgent', 0, { alarmLevel: 'urgent', trafficType: 'balloon' }),
    climbingTarget('important', 0, { alarmLevel: 'important' }),
    climbingTarget('low', 0, { alarmLevel: 'low', trackDegrees: null }),
    climbingTarget('none', 0),
  ];
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: targets } });
  let { map } = await renderLoadedMap(positionInstruments, traffic);

  await vi.waitFor(() => {
    let symbols = renderedSymbols(map);
    expect(symbols.map(({ id }) => id)).toEqual(targets.map(({ id }) => id));
    // Symbols in a shared layer are below all labels of that layer.
    expect(new Set(symbols.map(({ layer }) => layer.id)).size).toBe(targets.length);
  }, MAP_WAIT_TIMEOUT);
});

it('colors the climb of traffic until a warning needs the attention', async () => {
  let traffic = new TrafficStore();
  let climbs = {
    '000001': 5,
    '000002': -5,
    '000003': -0.3,
    '000004': 0.31,
  };
  let targets = Object.entries(climbs).map(([id, climb]) => climbingTarget(id, climb));
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: targets } });
  let { map } = await renderLoadedMap(positionInstruments, traffic);
  map.jumpTo({ zoom: 12 });

  async function expectColors(...colors: string[]) {
    await vi.waitFor(() => {
      let labels = targets.map(({ id }) => renderedLabel(map, id));
      expect(labels.map((label) => label.at(-1)?.[1])).toEqual(colors);
    }, MAP_WAIT_TIMEOUT);
  }
  function warn(alarmLevel: TrafficAlarmLevel) {
    let upserts = [{ ...targets[0]!, alarmLevel }];
    traffic.apply({ topic: 'traffic', value: { type: 'delta', value: { upserts, removed: [] } } });
  }

  let red = 'rgba(231,0,11,1)';
  let indigo = 'rgba(67,45,215,1)';
  let amber = expect.stringMatching(/^rgba\(25[345],15[2-4],/);
  await expectColors(red, indigo, CLIMB_GREY, amber);
  warn('low');
  await expectColors(CLIMB_WITHOUT_COLOR, indigo, CLIMB_GREY, amber);
  for (let [level, color] of [
    ['important', rgba(COLOR_ORANGE_500)],
    ['urgent', rgba(COLOR_RED_600)],
  ] as const) {
    warn(level);
    await expectColors(color, CLIMB_WITHOUT_COLOR, CLIMB_WITHOUT_COLOR, CLIMB_WITHOUT_COLOR);
  }
  warn('none');
  await expectColors(red, indigo, CLIMB_GREY, amber);
});

/** Applies a position of each target `seconds` after the start. The targets fly north. */
function applyTrafficPositions(
  traffic: TrafficStore,
  seconds: number,
  targets: PublishedTrafficTarget[],
) {
  let upserts = targets.map((target) => {
    let { latitudeDegrees, longitudeDegrees } = target.position;
    let position = { latitudeDegrees: latitudeDegrees + seconds / 1000, longitudeDegrees };
    return { ...target, position, positionTimeMilliseconds: seconds * 1000 };
  });
  traffic.apply({ topic: 'traffic', value: { type: 'delta', value: { upserts, removed: [] } } });
}

/** Returns a hex color in the format of the evaluated MapLibre colors. */
function rgba(hex: string): string {
  let channels = [1, 3, 5].map((start) => parseInt(hex.slice(start, start + 2), 16));
  return `rgba(${channels.join(',')},1)`;
}

async function trafficTrailFeatures(map: MapLibreMap) {
  let data = await map.getSource<GeoJSONSource>('traffic-trail')!.getData();
  if (data.type !== 'FeatureCollection') throw new Error('The trail is not a collection');
  return data.features;
}

it('shows the traffic trails independent of the relative altitude distance', async () => {
  let traffic = new TrafficStore();
  let { latitudeDegrees, longitudeDegrees } = positionInstruments.gps.position;
  let farPosition = { latitudeDegrees: latitudeDegrees + 0.05, longitudeDegrees };
  let targets = [
    climbingTarget('000001', 2),
    climbingTarget('000002', -2, { position: farPosition }),
  ];
  for (let seconds of [0, 1]) applyTrafficPositions(traffic, seconds, targets);
  let { map, view } = await renderLoadedMap(positionInstruments, traffic);
  async function expectClimbs(...climbs: number[]) {
    await vi.waitFor(async () => {
      let features = await trafficTrailFeatures(map);
      expect(features.map(({ properties }) => properties?.vario)).toEqual(climbs);
    }, MAP_WAIT_TIMEOUT);
  }

  await expectClimbs(2, -2);
  await view.rerender({ settings: settingsFixture({ relativeAltitudeDistance: 0 }) });
  applyTrafficPositions(traffic, 2, [climbingTarget('000001', 3)]);
  await expectClimbs(2, 3, -2);
});

it('does not update the traffic trail source while there are no trails', async () => {
  vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] });
  let { map } = await renderLoadedMap(positionInstruments);
  let setData = vi.spyOn(map.getSource<GeoJSONSource>('traffic-trail')!, 'setData');

  vi.advanceTimersByTime(5_000);
  await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));

  expect(setData).not.toHaveBeenCalled();
});

/** Returns the color of each rendered line of a layer. */
function lineColors(map: MapLibreMap, id: string): string[] {
  return map.queryRenderedFeatures({ layers: [id] }).map(({ layer }) => {
    if (layer.type !== 'line') throw new Error('The layer has no lines');
    return String(layer.paint?.['line-color']);
  });
}

it('shows the traffic trails in one color or not at all', async () => {
  let traffic = new TrafficStore();
  let targets = [climbingTarget('000001', 5), climbingTarget('000002', -5)];
  for (let seconds of [0, 1]) applyTrafficPositions(traffic, seconds, targets);
  let { map, view } = await renderLoadedMap(positionInstruments, traffic);
  map.jumpTo({ zoom: 12 });

  for (let [trafficTrailMode, colors] of [
    ['vario', [COLOR_INDIGO_700, COLOR_RED_600]],
    ['solid', [COLOR_SLATE_600]],
    ['off', []],
  ] as const) {
    await view.rerender({ settings: settingsFixture({ trafficTrailMode }) });
    await vi.waitFor(() => {
      expect(new Set(lineColors(map, 'traffic-trail'))).toEqual(new Set(colors.map(rgba)));
    }, MAP_WAIT_TIMEOUT);
  }
  expect(await trafficTrailFeatures(map)).toEqual([]);
});

it('removes the color of the traffic trails during an important or urgent warning', async () => {
  let traffic = new TrafficStore();
  let target = climbingTarget('000001', 5);
  for (let seconds of [0, 1]) applyTrafficPositions(traffic, seconds, [target]);
  let { map } = await renderLoadedMap(positionInstruments, traffic);
  map.jumpTo({ zoom: 12 });
  let ownColor = map.getPaintProperty('trail', 'line-color');

  for (let [index, [alarmLevel, color]] of (
    [
      ['low', COLOR_RED_600],
      ['important', COLOR_SLATE_600],
      ['urgent', COLOR_SLATE_600],
      ['none', COLOR_RED_600],
    ] as const
  ).entries()) {
    applyTrafficPositions(traffic, index + 2, [{ ...target, alarmLevel }]);
    await vi.waitFor(() => {
      expect(new Set(lineColors(map, 'traffic-trail'))).toEqual(new Set([rgba(color)]));
    }, MAP_WAIT_TIMEOUT);
  }
  expect(map.getPaintProperty('trail', 'line-color')).toEqual(ownColor);
});

it('dims the trails of other traffic as soon as the details of a target open', async () => {
  vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] });
  let traffic = new TrafficStore();
  let targets = [climbingTarget('000001', 2), climbingTarget('000002', -2)];
  for (let seconds of [0, 1]) applyTrafficPositions(traffic, seconds, targets);
  let { map, mapState } = await renderLoadedMap(positionInstruments, traffic);
  async function expectOpacities(climbing: number, sinking: number) {
    await vi.waitFor(async () => {
      let features = await trafficTrailFeatures(map);
      let opacities = features.map(({ properties }) => [properties?.vario, properties?.opacity]);
      expect(Object.fromEntries(opacities)).toEqual({ 2: climbing, '-2': sinking });
    }, MAP_WAIT_TIMEOUT);
  }

  await expectOpacities(1, 1);
  mapState.selectedTraffic = targets[0];
  await expectOpacities(1, 0.35);
  // `vi.waitFor()` advances the interval, which then requests an update for the next frame.
  await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));

  // A new report of the open target waits for the interval.
  let setData = vi.spyOn(map.getSource<GeoJSONSource>('traffic-trail')!, 'setData');
  mapState.selectedTraffic = { ...targets[0] };
  await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  expect(setData).not.toHaveBeenCalled();

  mapState.selectedTraffic = undefined;
  await expectOpacities(1, 1);
});

it('shows the flight track of the open target in the colors of its traffic trail', async () => {
  let traffic = new TrafficStore();
  let target = climbingTarget('000001', 5);
  let other = climbingTarget('000002', 0);
  let { map, mapState } = await renderLoadedMap(positionInstruments, traffic);
  mapState.followMode = false;
  map.jumpTo({ center: [6, 50.05], zoom: 13 });
  let points = [weglideTrackPoint(0), weglideTrackPoint(100, 1500)];
  let track = { serverUnixMilliseconds: 100_000, parts: [points] };
  mapState.selectedTraffic = target;
  mapState.flightTrack = new FlightTrack(track, 100_000);
  async function expectColor(color: string) {
    await vi.waitFor(() => {
      expect(new Set(lineColors(map, 'flight-track'))).toEqual(new Set([rgba(color)]));
    }, MAP_WAIT_TIMEOUT);
  }

  await expectColor(COLOR_RED_600);
  applyTrafficPositions(traffic, 0, [{ ...other, alarmLevel: 'important' }]);
  await expectColor(COLOR_SLATE_600);
  applyTrafficPositions(traffic, 1, [{ ...other, alarmLevel: 'low' }]);
  await expectColor(COLOR_RED_600);
  mapState.selectedTraffic = { ...target, trafficType: 'towPlane' };
  await expectColor(COLOR_SLATE_600);

  mapState.flightTrack = undefined;
  await vi.waitFor(() => expect(map.getLayer('flight-track')).toBeUndefined(), MAP_WAIT_TIMEOUT);
});

/** Returns the color and the opacity of the first rendered line of a layer. */
function linePaint(map: MapLibreMap, id: string) {
  let [line] = map.queryRenderedFeatures({ layers: [id] });
  if (line?.layer.type !== 'line') throw new Error('The layer has no lines');
  return {
    color: String(line.layer.paint?.['line-color']),
    opacity: line.layer.paint?.['line-opacity'],
  };
}

it('shows the flight track as a magenta route when the map is zoomed out', async () => {
  let traffic = new TrafficStore();
  let other = climbingTarget('000002', 0);
  let { map, mapState } = await renderLoadedMap(positionInstruments, traffic);
  mapState.followMode = false;
  let points = [weglideTrackPoint(0), weglideTrackPoint(1000, 1500), weglideTrackPoint(1400)];
  let track = { serverUnixMilliseconds: 1_400_000, parts: [points.slice(0, 2), points.slice(2)] };
  mapState.selectedTraffic = climbingTarget('000001', 5);
  mapState.flightTrack = new FlightTrack(track, 1_400_000);
  async function expectOpacities(track: number, route: number) {
    await vi.waitFor(() => {
      expect(linePaint(map, 'flight-track').opacity).toBe(track);
      expect(linePaint(map, 'flight-track-gaps').opacity).toBe(track);
      expect(linePaint(map, 'flight-route').opacity).toBe(route);
      expect(linePaint(map, 'flight-route-gaps').opacity).toBe(route);
    }, MAP_WAIT_TIMEOUT);
  }
  // The flight of 156 km does not fit into the map at zoom 9.
  map.jumpTo({ center: [6, 51], zoom: 9 });
  await expectOpacities(0, 1);
  map.jumpTo({ zoom: 9.4 });
  await expectOpacities(1, 0);

  map.jumpTo({ zoom: 8 });
  await expectOpacities(0, 1);
  applyTrafficPositions(traffic, 0, [{ ...other, alarmLevel: 'important' }]);
  await vi.waitFor(() => {
    let { color } = linePaint(map, 'flight-route-live-gaps');
    expect(color).toBe(rgba(COLOR_SLATE_600));
  }, MAP_WAIT_TIMEOUT);
  applyTrafficPositions(traffic, 1, [other]);
  await vi.waitFor(() => {
    let { color } = linePaint(map, 'flight-route-live-gaps');
    expect(color).toBe(rgba(COLOR_FUCHSIA_900));
  }, MAP_WAIT_TIMEOUT);
});

it('changes to the climb colors above the zoom that shows the whole flight', async () => {
  let { map, mapState } = await renderLoadedMap(positionInstruments);
  mapState.followMode = false;
  let container = map.getContainer();
  container.style.height = '600px';
  map.resize();
  let points = [weglideTrackPoint(0), weglideTrackPoint(100, 1500)];
  let track = { serverUnixMilliseconds: 100_000, parts: [points] };
  mapState.selectedTraffic = climbingTarget('000001', 5);
  mapState.flightTrack = new FlightTrack(track, 100_000);
  async function expectOpacities(track: number, route: number) {
    await vi.waitFor(() => {
      expect(linePaint(map, 'flight-track').opacity).toBe(track);
      expect(linePaint(map, 'flight-route-live').opacity).toBe(route);
    }, MAP_WAIT_TIMEOUT);
  }

  // The flight of 11 km fits into the map area at zoom 11.1, and beside a sheet at zoom 9.8.
  map.jumpTo({ center: [6, 50.05], zoom: 11.5 });
  await expectOpacities(0, 1);
  map.jumpTo({ padding: { top: 0, right: 0, bottom: 300, left: 0 } });
  await expectOpacities(1, 0);
});

it('marks the takeoff, the hours, and the direction on the route', async () => {
  let traffic = new TrafficStore();
  let other = climbingTarget('000002', 0);
  let { map, mapState } = await renderLoadedMap(positionInstruments, traffic);
  mapState.followMode = false;
  let container = map.getContainer();
  container.style.height = '600px';
  map.resize();
  // The flight goes 45 km to the north and 45 km to the east in 3 hours. The map shows it at zoom 8.7.
  let takeoffUnixMilliseconds = new Date(2026, 6, 4, 12, 14).getTime();
  let positions = [0, 3].map((hours) => ({
    unixMilliseconds: takeoffUnixMilliseconds + hours * 3_600_000,
    position: {
      latitudeDegrees: 50 + (0.4 / 3) * hours,
      longitudeDegrees: 6 + (0.625 / 3) * hours,
    },
    altitudeMslMeters: 1000,
  }));
  let serverUnixMilliseconds = positions[1]!.unixMilliseconds;
  mapState.selectedTraffic = climbingTarget('000001', 5);
  mapState.weglideFlight = weglideFlight({ takeoffUnixMilliseconds });
  mapState.flightTrack = new FlightTrack({ serverUnixMilliseconds, parts: [positions] }, 0);
  // A query also returns circles below the minimum zoom of their layer.
  let layers = ['takeoff-label', 'arrows', 'hour-labels'].map((name) => `flight-route-${name}`);
  async function expectMarks(...counts: number[]) {
    await vi.waitFor(() => {
      let rendered = layers.map((id) => map.queryRenderedFeatures({ layers: [id] }).length);
      expect(rendered).toEqual(counts);
    }, MAP_WAIT_TIMEOUT);
  }

  map.jumpTo({ center: [6.3, 50.2], zoom: 8.6 });
  await expectMarks(1, 3, 2);
  let [arrow] = map.queryRenderedFeatures({ layers: ['flight-route-arrows'] });
  expect(arrow?.layer.layout).toMatchObject({ 'icon-rotate': expect.closeTo(45, 0) });
  expect(
    map.queryRenderedFeatures({ layers: ['flight-route-takeoff-label'] })[0]?.properties.text,
  ).toMatch(/^Unterwössen\n12:14/);
  // Far out, the marks are too close to each other.
  map.jumpTo({ zoom: 7.4 });
  await expectMarks(1, 0, 0);
  map.jumpTo({ center: [6, 50], zoom: 9.7 });
  await expectMarks(1, 0, 0);

  let color = () => map.getPaintProperty('flight-route-takeoff-label', 'text-color');
  expect(color()).toBe(COLOR_FUCHSIA_950);
  applyTrafficPositions(traffic, 0, [{ ...other, alarmLevel: 'urgent' }]);
  await vi.waitFor(() => expect(color()).toBe(COLOR_SLATE_600), MAP_WAIT_TIMEOUT);

  // WeGlide does not always find the glider.
  mapState.weglideFlight = undefined;
  await expectMarks(0, 0, 0);
});

it('updates only the live part of the flight track after a report', async () => {
  let { map, mapState } = await renderLoadedMap(positionInstruments);
  let points = [weglideTrackPoint(0), weglideTrackPoint(100, 1500)];
  let track = new FlightTrack({ serverUnixMilliseconds: 100_000, parts: [points] }, 100_000);
  mapState.flightTrack = track;
  let source = (id: string) => map.getSource<GeoJSONSource>(id);
  await vi.waitFor(() => {
    expect(source('flight-track-live')).toBeDefined();
    expect(source('flight-route-live')).toBeDefined();
  }, MAP_WAIT_TIMEOUT);
  let recorded = ['flight-track', 'flight-route'].map((id) => vi.spyOn(source(id)!, 'setData'));
  let live = ['flight-track-live', 'flight-route-live'].map((id) =>
    vi.spyOn(source(id)!, 'setData'),
  );

  track.extend([
    { milliseconds: 101_000, coordinates: [6, 51], altitudeMeters: 1500, sourceChanges: 0 },
  ]);
  await vi.waitFor(() => {
    for (let setData of live) expect(setData).toHaveBeenCalledOnce();
  });
  for (let setData of recorded) expect(setData).not.toHaveBeenCalled();
});

it('hides the traffic without a warning in the view of a whole flight', async () => {
  vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] });
  let traffic = new TrafficStore();
  let open = climbingTarget('000001', 5);
  let warned = climbingTarget('000002', -5, { alarmLevel: 'low' });
  let other = climbingTarget('000003', 0);
  for (let seconds of [0, 1]) applyTrafficPositions(traffic, seconds, [open, warned, other]);
  let { map, mapState } = await renderLoadedMap(positionInstruments, traffic);
  async function expectShown(...numbers: number[]) {
    let ids = numbers.map((number) => `00000${number}`);
    let climbs = numbers.map((number) => [5, -5, 0][number - 1]);
    await vi.waitFor(async () => {
      let data = await map.getSource<GeoJSONSource>('traffic')!.getData();
      let { features } = data as GeoJSON.FeatureCollection;
      expect(features.map(({ id }) => id).toSorted()).toEqual(ids);
      let trails = await trafficTrailFeatures(map);
      expect(trails.map(({ properties }) => properties?.vario)).toEqual(climbs);
    }, MAP_WAIT_TIMEOUT);
  }

  mapState.selectedTraffic = open;
  await expectShown(1, 2, 3);
  mapState.wholeFlight = true;
  await expectShown(1, 2);

  applyTrafficPositions(traffic, 2, [warned, { ...other, alarmLevel: 'urgent' }]);
  await expectShown(1, 2, 3);
  applyTrafficPositions(traffic, 3, [{ ...warned, alarmLevel: 'none' }, other]);
  await expectShown(1);

  mapState.wholeFlight = false;
  await expectShown(1, 2, 3);
});

/** Returns the marked target as its position, the ends of the line, and the label with its position. */
async function selectedTraffic(map: MapLibreMap) {
  let data = await map.getSource<GeoJSONSource>('selected-traffic')!.getData();
  if (data.type !== 'FeatureCollection') throw new Error('The marked target is not a collection');
  let parts = data.features.map(({ properties, geometry }) => {
    if (geometry.type !== 'Point' && geometry.type !== 'LineString') throw new Error(geometry.type);
    return [properties?.kind, { ...properties, coordinates: geometry.coordinates }];
  });
  return Object.fromEntries(parts);
}

it('marks the open traffic target and links it to the ownship', async () => {
  let { map, mapState, view } = await renderLoadedMap(positionInstruments);
  let expectMarked = (expected: object) =>
    vi.waitFor(async () => expect(await selectedTraffic(map)).toEqual(expected), MAP_WAIT_TIMEOUT);
  let ownship = [6.187, 50.824];
  await expectMarked({});

  // At zoom 12, the ends of the line are about 180 pixels apart.
  map.jumpTo({ zoom: 12 });
  let target = trafficTarget('000001', {
    position: { latitudeDegrees: 50.824, longitudeDegrees: 6.217 },
  });
  mapState.selectedTraffic = target;
  let line = { kind: 'line', coordinates: [ownship, [6.217, 50.824]] };
  let marked = { kind: 'target', coordinates: [6.217, 50.824] };
  let label = { kind: 'label', text: '2.1 km  090°' };
  let onLine = { ...label, onLine: true, coordinates: [expect.closeTo(6.202, 6), 50.824] };
  let nextToTarget = { ...label, onLine: false, coordinates: [6.217, 50.824] };
  await expectMarked({ target: marked, line, label: onLine });

  // The line is too short.
  map.jumpTo({ zoom: 11 });
  await expectMarked({ target: marked, line, label: nextToTarget });
  map.jumpTo({ zoom: 12 });
  await expectMarked({ target: marked, line, label: onLine });

  // A sheet covers the middle of the line.
  mapState.followMode = false;
  map.jumpTo({ center: [6.217, 50.824], padding: { left: map.getCanvas().clientWidth - 100 } });
  await expectMarked({ target: marked, line, label: nextToTarget });
  map.jumpTo({ center: [6.202, 50.824], padding: { left: 0 } });
  await expectMarked({ target: marked, line, label: onLine });
  // The middle of the line is outside the map.
  map.jumpTo({ center: [6.202, 50.924] });
  await expectMarked({ target: marked, line, label: nextToTarget });

  await view.rerender({ instruments });
  await expectMarked({ target: marked });
  mapState.selectedTraffic = undefined;
  await expectMarked({});
});

it('removes the mark of a target that is not in the traffic after a seek', async () => {
  let traffic = new TrafficStore();
  let target = trafficTarget('000001');
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
  let { map, mapState } = await renderLoadedMap(positionInstruments, traffic);
  let expectParts = (parts: string[]) =>
    vi.waitFor(async () => {
      expect(Object.keys(await selectedTraffic(map))).toEqual(parts);
    }, MAP_WAIT_TIMEOUT);
  mapState.selectedTraffic = target;
  await expectParts(['target', 'line', 'label']);

  traffic.clearHistory();
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [] } });
  await expectParts([]);
});

it('links a target across the antimeridian on the short way', async () => {
  let gps = { ...positionInstruments.gps, position: { latitudeDegrees: 0, longitudeDegrees: 179 } };
  let { map, mapState } = await renderLoadedMap({ ...positionInstruments, gps });
  mapState.selectedTraffic = trafficTarget('000001', {
    position: { latitudeDegrees: 0, longitudeDegrees: -179 },
  });

  await vi.waitFor(async () => {
    expect(await selectedTraffic(map)).toMatchObject({
      target: { coordinates: [-179, 0] },
      line: {
        coordinates: [
          [179, 0],
          [181, 0],
        ],
      },
      label: { text: '222 km  090°', coordinates: [181, 0] },
    });
  }, MAP_WAIT_TIMEOUT);
});

describe('the distance circles', () => {
  async function renderCircles() {
    let rendered = await renderLoadedMap(positionInstruments);
    let { map } = rendered;
    let expectCircles = (expected: number[]) =>
      vi.waitFor(
        () => expect(drawnDistanceCircles(map).distances).toEqual(expected),
        MAP_WAIT_TIMEOUT,
      );
    let expectFirstText = (expected: string) =>
      vi.waitFor(
        () => expect(drawnDistanceCircles(map).labels[0]?.text).toBe(expected),
        MAP_WAIT_TIMEOUT,
      );
    return { ...rendered, expectCircles, expectFirstText };
  }

  it('show the selected unit and need a position', async () => {
    let { map, view, expectCircles, expectFirstText } = await renderCircles();
    map.jumpTo({ zoom: 10 });
    await expectCircles([5, 10]);

    let units = { ...metricUnits, distance: 'nm' as const };
    await view.rerender({ settings: settingsFixture({ units }) });
    await expectCircles([2, 5]);
    await expectFirstText('2 nm');

    await view.rerender({ instruments });
    await expectCircles([]);
    await view.rerender({ instruments: positionInstruments });
    await expectCircles([2, 5]);
  });

  it('show their labels in the format of the language', async () => {
    onTestFinished(() => applyLocaleSetting(null));
    let { map, expectFirstText } = await renderCircles();
    map.jumpTo({ zoom: 13 });
    await expectFirstText('0.5 km');

    applyLocaleSetting('de');
    await expectFirstText('0,5 km');
  });

  it('do not show in the task editor', async () => {
    let { map, view, expectCircles } = await renderCircles();
    map.jumpTo({ zoom: 10 });
    await expectCircles([5, 10]);

    await view.rerender({ showTaskLabels: true });
    await expectCircles([]);
    await view.rerender({ showTaskLabels: false });
    await expectCircles([5, 10]);
  });

  it('show only while their setting is on', async () => {
    let { view, expectCircles } = await renderCircles();
    await expectCircles([2, 5]);

    await view.rerender({ settings: settingsFixture({ distanceCircles: false }) });
    await expectCircles([]);
    await view.rerender({ settings: settingsFixture() });
    await expectCircles([2, 5]);
  });

  it('keep their labels out of the covered parts of the map', async () => {
    let { map, mapState } = await renderCircles();
    let { clientWidth, clientHeight } = map.getCanvas();
    let middle = { x: clientWidth / 2, y: clientHeight / 2 };
    let radius = 2000 * pixelsPerMeter(50.824, 11);
    let expectLabel = (x: number, y: number) =>
      vi.waitFor(() => {
        let [label] = drawnDistanceCircles(map).labels;
        expect(label.x).toBeCloseTo(x, 0);
        expect(label.y).toBeCloseTo(y, 0);
      }, MAP_WAIT_TIMEOUT);
    await expectLabel(middle.x, middle.y - radius);

    // The upper 20 pixels of the circle are covered. The label needs 14 pixels below them.
    let expectLowered = () =>
      expectLabel(middle.x - Math.sqrt(radius ** 2 - (radius - 34) ** 2), middle.y - radius + 34);
    let covered = middle.y - radius + 20;
    mapState.followMode = false;
    setPaddingInPlace(map, { top: covered, right: 0, bottom: 0, left: 0 });
    await expectLowered();

    setPaddingInPlace(map, { top: 0, right: 0, bottom: 0, left: 0 });
    await expectLabel(middle.x, middle.y - radius);
    map.getContainer().style.setProperty('--safe-area-top', `${covered}px`);
    map.resize();
    await expectLowered();
  });
});

it('reports the visible area for the traffic requests while the map moves', async () => {
  let client: UpdraftClient = new FakeClient();
  let setViewport = vi.spyOn(client, 'setTrafficViewport');
  let { map, mapState } = await renderLoadedMap(positionInstruments, new TrafficStore(), client);
  async function expectCurrentBounds() {
    await vi.waitFor(() => {
      expect(setViewport).toHaveBeenLastCalledWith(map.getBounds().toArray().flat());
    }, MAP_WAIT_TIMEOUT);
  }
  // The map moves to the ownship after it is loaded.
  mapState.followMode = false;
  await expectCurrentBounds();

  let calls = setViewport.mock.calls.length;
  for (let longitude of [7, 8, 9]) map.jumpTo({ center: [longitude, 50] });
  expect(setViewport).toHaveBeenCalledTimes(calls);
  await expectCurrentBounds();
  expect(setViewport).toHaveBeenCalledTimes(calls + 1);
});

it('shows an old traffic position as a dot with the name and the age', async () => {
  let traffic = new TrafficStore();
  let old = { stale: true, old: true, positionAgeSeconds: 750 };
  let targets = [climbingTarget('000001', 2, old), climbingTarget('000002', 2)];
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: targets } });
  let { map } = await renderLoadedMap(positionInstruments, traffic);

  for (let [zoom, label] of [
    [7.9, null],
    [8, [['AB'], ['  12 min']]],
    [12, [['AB'], ['  12 min']]],
  ] as const) {
    map.jumpTo({ zoom });
    await vi.waitFor(() => {
      // MapLibre does not draw a symbol without an icon and without a text.
      let drawn = renderedLayout(map, '000001') !== undefined;
      expect(drawn ? renderedLabel(map, '000001') : null).toEqual(label);
      let dots = map.queryRenderedFeatures({ layers: ['traffic-old'] });
      expect(dots.map(({ id }) => id)).toEqual(['000001']);
    }, MAP_WAIT_TIMEOUT);
  }
  let layers = renderedSymbols(map).map(({ id, layer }) => [id, layer.id]);
  expect(layers).toEqual([
    ['000002', 'traffic-directional'],
    ['000001', 'traffic-old-label'],
  ]);
});

describe('the rings of buddies', () => {
  let buddy = (buddyColor: BuddyColor) => trafficRecord({ buddyColor });
  let records = { '000001': buddy('red'), '000002': buddy('green'), '000003': buddy('white') };

  /** Returns the evaluated color, opacity, and radius of the ring around each target. */
  function readRings(map: MapLibreMap) {
    let rings = map.queryRenderedFeatures({ layers: ['traffic-buddy-ring'] });
    return Object.fromEntries(
      rings.map(({ id, layer }) => {
        let paint = layer.paint as Record<string, object | number>;
        let color = paint['circle-stroke-color']!.toString();
        return [id, [color, paint['circle-stroke-opacity'], paint['circle-radius']]];
      }),
    );
  }

  it('follow the records and the age of the target', async () => {
    let traffic = new TrafficStore();
    let targets = [
      climbingTarget('000001', 0),
      climbingTarget('000002', 0, { stale: true }),
      climbingTarget('000003', 0, { stale: true, old: true, positionAgeSeconds: 750 }),
      climbingTarget('000004', 0),
    ];
    traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: targets } });
    let { map, view } = await renderLoadedMap(positionInstruments, traffic);
    map.jumpTo({ zoom: 12 });
    expect(readRings(map)).toEqual({});

    await view.rerender({ trafficRecords: records });
    await vi.waitFor(() => {
      expect(readRings(map)).toEqual({
        '000001': [rgba(COLOR_RED_400), 1, 15],
        '000002': [rgba(COLOR_EMERALD_300), 0.45, 15],
        '000003': [rgba(COLOR_WHITE), 0.45, 8],
      });
    }, MAP_WAIT_TIMEOUT);

    await view.rerender({ trafficRecords: { '000001': buddy('white') } });
    await vi.waitFor(() => {
      expect(readRings(map)).toEqual({ '000001': [rgba(COLOR_WHITE), 1, 15] });
    }, MAP_WAIT_TIMEOUT);
  });

  it('are muted during an important or urgent warning of another target', async () => {
    let traffic = new TrafficStore();
    let targets = ['000001', '000002'].map((id) => climbingTarget(id, 0));
    traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: targets } });
    let { map, view } = await renderLoadedMap(positionInstruments, traffic);
    map.jumpTo({ zoom: 12 });
    await view.rerender({ trafficRecords: records });

    let red = [rgba(COLOR_RED_400), 1, 15];
    let green = [rgba(COLOR_EMERALD_300), 1, 15];
    let mutedGreen = [rgba(MUTED_BUDDY_COLORS.green), 0.45, 15];
    for (let [alarmLevel, expected] of [
      ['low', green],
      ['important', mutedGreen],
      ['urgent', mutedGreen],
      ['none', green],
    ] as const) {
      let upserts = [{ ...targets[0]!, alarmLevel }];
      traffic.apply({
        topic: 'traffic',
        value: { type: 'delta', value: { upserts, removed: [] } },
      });
      await vi.waitFor(() => {
        expect(readRings(map)).toEqual({ '000001': red, '000002': expected });
      }, MAP_WAIT_TIMEOUT);
    }
  });
});

it('queries traffic within the transparent 24 pixel hit radius', async () => {
  let traffic = new TrafficStore();
  let position = { latitudeDegrees: 50.823, longitudeDegrees: 6.186 };
  traffic.apply({
    topic: 'traffic',
    value: {
      type: 'snapshot',
      value: [
        trafficTarget('000001', {
          position,
          altitudeMslMeters: 500,
          trackDegrees: 90,
        }),
      ],
    },
  });
  let { map, view } = await renderLoadedMap(instruments, traffic);

  await vi.waitFor(() => {
    expect(map.getLayer('traffic-hit')).toBeDefined();
  }, MAP_WAIT_TIMEOUT);

  let targetPoint = map.project([position.longitudeDegrees, position.latitudeDegrees]);
  await vi.waitFor(() => {
    let features = map.queryRenderedFeatures(targetPoint, { layers: ['traffic-hit'] });
    expect(features.map(({ id }) => id)).toEqual(['000001']);
  }, MAP_WAIT_TIMEOUT);

  let inside = map.queryRenderedFeatures([targetPoint.x + 23, targetPoint.y], {
    layers: ['traffic-hit'],
  });
  let outside = map.queryRenderedFeatures([targetPoint.x + 25, targetPoint.y], {
    layers: ['traffic-hit'],
  });

  expect(map.getPaintProperty('traffic-hit', 'circle-radius')).toBe(24);
  expect(map.getPaintProperty('traffic-hit', 'circle-opacity')).toBe(0);
  expect(inside.map(({ id }) => id)).toEqual(['000001']);
  expect(outside).toEqual([]);

  await view.rerender({ settings: settingsFixture({ developerMode: true, hitAreas: true }) });
  await vi.waitFor(() => {
    expect(map.getPaintProperty('traffic-hit', 'circle-opacity')).toBe(0.2);
  }, MAP_WAIT_TIMEOUT);

  let visible = map.queryRenderedFeatures([targetPoint.x + 23, targetPoint.y], {
    layers: ['traffic-hit'],
  });
  expect(map.getPaintProperty('traffic-hit', 'circle-radius')).toBe(24);
  expect(visible.map(({ id }) => id)).toEqual(inside.map(({ id }) => id));
});

it.each([
  { option: 'tileBoundaries', property: 'showTileBoundaries' },
  { option: 'collisionBoxes', property: 'showCollisionBoxes' },
  { option: 'mapPadding', property: 'showPadding' },
  { option: 'overdraw', property: 'showOverdrawInspector' },
  { option: 'continuousRedraw', property: 'repaint' },
] as const)(
  'applies $option only in developer mode, also in the weather view',
  async ({ option, property }) => {
    let mapState = new MapState();
    let settings = settingsFixture({ developerMode: true, [option]: true });
    let view = await render(MapComponent, { ...mapProps(mapState), settings });
    await vi.waitFor(() => expect(mapState.map?.[property]).toBe(true), MAP_WAIT_TIMEOUT);
    let map = mapState.map!;

    mapState.weatherImages = { satellite: null, rain: null };
    await view.rerender({ settings: { ...settings, developerMode: false } });
    expect(map[property]).toBe(false);

    await view.rerender({ settings });
    expect(map[property]).toBe(true);

    await view.rerender({ settings: { ...settings, [option]: false } });
    expect(map[property]).toBe(false);
  },
);

it('starts the continuous redraw after the first idle event', async () => {
  let mapState = new MapState();
  let settings = settingsFixture({ developerMode: true, continuousRedraw: true });
  let idle = vi.fn();
  render(MapComponent, { ...mapProps(mapState), settings });
  await vi.waitFor(() => expect(mapState.map).toBeDefined(), MAP_WAIT_TIMEOUT);
  mapState.map!.once('idle', idle);

  await vi.waitFor(() => expect(mapState.map!.repaint).toBe(true), MAP_WAIT_TIMEOUT);

  expect(idle).toHaveBeenCalledOnce();
});

it('merges the traffic changes of one frame into one source update', async () => {
  let traffic = new TrafficStore();
  let targets = ['000001', '000002'].map((id) => trafficTarget(id));
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: targets } });
  let map = await renderMap({ generation: 0, sources: [] }, traffic);
  await vi.waitFor(() => expect(map.getSource('traffic')).toBeDefined(), MAP_WAIT_TIMEOUT);
  let source = map.getSource<GeoJSONSource>('traffic')!;
  async function expectCurrentTargets() {
    await vi.waitFor(async () => {
      let expected = trafficFeatureCollection(traffic.current.values(), {
        altitudeUnit: 'm',
        verticalSpeedUnit: 'm/s',
        climbAverageMethod: 'smoothed20s',
        ownship: null,
        relativeAltitudeDistance: 10_000,
      });
      expect(await source.getData()).toEqual(expected);
    }, MAP_WAIT_TIMEOUT);
  }
  await expectCurrentTargets();
  let updateData = vi.spyOn(source, 'updateData');

  for (let value of [
    { upserts: [trafficTarget('000002', { trackDegrees: 90 })], removed: [] },
    { upserts: [trafficTarget('000003')], removed: ['000001'] },
    { upserts: [trafficTarget('000003', { altitudeMslMeters: 500 })], removed: [] },
  ]) {
    traffic.apply({ topic: 'traffic', value: { type: 'delta', value } });
  }

  await expectCurrentTargets();
  expect(updateData).toHaveBeenCalledOnce();
});

it('rebuilds the traffic once for all ownship changes during an update', async () => {
  let traffic = new TrafficStore();
  let target = trafficTarget('000001', { altitudeMslMeters: 500 });
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
  let instruments = $state.raw(positionInstruments);
  let mapState = new MapState();
  // `rerender()` marks all props as changed. A getter changes only the instruments.
  await render(MapComponent, {
    ...mapProps(mapState),
    traffic,
    get instruments() {
      return instruments;
    },
  });
  await vi.waitFor(
    () => expect(mapState.map?.getSource('traffic')).toBeDefined(),
    MAP_WAIT_TIMEOUT,
  );
  let source = mapState.map!.getSource<GeoJSONSource>('traffic')!;
  async function expectAltitude(altitude: string) {
    await vi.waitFor(async () => {
      let data = await source.getData();
      expect(data).toMatchObject({ features: [{ properties: { altitude } }] });
    }, MAP_WAIT_TIMEOUT);
  }
  await expectAltitude('+90 m');
  let complete = () => {};
  let running = new Promise<void>((resolve) => (complete = resolve));
  let setData = vi.spyOn(source, 'setData').mockReturnValueOnce(running);

  function changeAltitude(altitudeMeters: number) {
    instruments = {
      ...positionInstruments,
      gps: { ...positionInstruments.gps, altitudeMeters },
    };
  }

  changeAltitude(420);
  await vi.waitFor(() => expect(setData).toHaveBeenCalledOnce(), MAP_WAIT_TIMEOUT);
  for (let altitudeMeters of [430, 440, 450]) {
    changeAltitude(altitudeMeters);
    await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  }
  expect(setData).toHaveBeenCalledOnce();
  complete();

  await expectAltitude('+50 m');
  expect(setData).toHaveBeenCalledTimes(2);
});

/** Adds one sample about 33 m north of the previous sample. */
function applyTrailSample(trail: TrailStore, seconds: number, maxAltitudeMslMeters = 1_000) {
  trail.apply({
    topic: 'trail',
    value: {
      recordingStart: 0,
      sample: {
        unixMilliseconds: seconds * 1_000,
        position: { latitudeDegrees: 50.82 + seconds * 0.0003, longitudeDegrees: 6.18 },
        altitudeMslMeters: 1_000,
        altitudeAglMeters: 800,
        varioMetersPerSecond: 1,
        verticalSpeedMetersPerSecond: 0.5,
        nettoMetersPerSecond: 1,
        relativeVarioMetersPerSecond: 1,
        estimatedNettoMetersPerSecond: 1,
        estimatedRelativeVarioMetersPerSecond: 1,
      },
      maxAltitudeMslMeters,
      maxAltitudeAglMeters: 800,
    },
  });
}

it('renders the trail segments before and after the source exists', async () => {
  let trail = new TrailStore(new FakeClient());
  applyTrailSample(trail, 0);
  applyTrailSample(trail, 1);
  let mapState = new MapState();
  await render(MapComponent, { ...mapProps(mapState), trail });
  await vi.waitFor(() => expect(mapState.map?.getSource('trail')).toBeDefined(), MAP_WAIT_TIMEOUT);
  let source = mapState.map!.getSource<GeoJSONSource>('trail')!;

  applyTrailSample(trail, 2);

  await vi.waitFor(async () => {
    let data = await source.getData();
    expect(data.type === 'FeatureCollection' && data.features.map(({ id }) => id)).toEqual([
      1_000, 2_000,
    ]);
  }, MAP_WAIT_TIMEOUT);
});

it('outlines an engine run and shows its markers only from zoom 10', async () => {
  let trail = new TrailStore(new FakeClient());
  for (let seconds of [0, 10, 20]) applyTrailSample(trail, seconds);
  let { map } = await renderTrail(trail, new SettingsStore());
  applyTrailSample(trail, 30);
  trail.apply({ topic: 'trailEngineRuns', value: [engineRunFixture(10_000, 20_000)] });

  /** Returns the IDs of the rendered segments, which are unique without duplicates in a tile. */
  function rendered(layer: string): unknown[] {
    let features = map.queryRenderedFeatures({ layers: [layer] });
    return [...new Set(features.map(({ id }) => id))].sort();
  }
  await vi.waitFor(() => {
    expect(rendered('trail-engine-markers')).toEqual([20_000, 30_000]);
    expect(rendered('trail-engine-icons')).toEqual([20_000]);
  }, MAP_WAIT_TIMEOUT);
  let halos = map.queryRenderedFeatures({ layers: ['trail-halo'] });
  let widths = halos.map(({ id, layer }) => [
    id,
    layer.type === 'line' && layer.paint?.['line-width'],
  ]);
  expect(Object.fromEntries(widths)).toEqual({ 10_000: 5, 20_000: 7, 30_000: 5 });

  map.setZoom(9.9);
  await vi.waitFor(() => {
    expect(rendered('trail-engine-markers')).toEqual([]);
    expect(rendered('trail')).toEqual([10_000, 20_000, 30_000]);
  }, MAP_WAIT_TIMEOUT);
});

it.each<[string, (trail: TrailStore) => void]>([
  [
    'a drift rebuild',
    (trail) => {
      let wind = { directionDegrees: 270, speedMetersPerSecond: 10, stale: false };
      let derived = { ...EMPTY_DERIVED_INSTRUMENTS, wind };
      trail.apply({ topic: 'settings', value: settingsFixture({ trailDriftCompensation: true }) });
      trail.apply({ topic: 'instruments', value: instrumentsFixture({ derived }) });
    },
  ],
  ['a reset', (trail) => trail.apply({ topic: 'trail', value: null })],
])('merges the trail changes of one frame with %s', async (_name, change) => {
  let trail = new TrailStore(new FakeClient());
  for (let seconds of [0, 1, 2]) applyTrailSample(trail, seconds);
  let { source } = await renderTrail(trail, new SettingsStore());
  let updateData = vi.spyOn(source, 'updateData');

  applyTrailSample(trail, 3);
  change(trail);
  for (let seconds of [4, 5, 40, 41]) applyTrailSample(trail, seconds);

  await vi.waitFor(async () => {
    let { features } = trail.segments.featureCollection();
    expect(features.at(-1)?.id).toBe(41_000);
    expect(await source.getData()).toEqual({ type: 'FeatureCollection', features });
  }, MAP_WAIT_TIMEOUT);
  expect(updateData).toHaveBeenCalledOnce();
});

it('logs the errors of a tile and of the style', async () => {
  addProtocol('failing', () => Promise.reject(new Error('Could not read the tile')));
  let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
  let mapState = new MapState();
  await render(MapComponent, mapProps(mapState));
  await vi.waitFor(() => expect(mapState.map?.loaded()).toBe(true), MAP_WAIT_TIMEOUT);
  let map = mapState.map!;

  map.jumpTo({ center: [1.5, 1.5], zoom: 6 });
  // The bounds are inside one tile. MapLibre loads the parents of a failed tile down to `minzoom`.
  let bounds: [number, number, number, number] = [1, 1, 2, 2];
  let tiles = ['failing://{z}/{x}/{y}'];
  map.addSource('test', { type: 'vector', tiles, bounds, minzoom: 6, maxzoom: 6 });
  map.addLayer({ id: 'test', type: 'line', source: 'test', 'source-layer': 'test' });
  await vi.waitFor(() => expect(warn).toHaveBeenCalledOnce(), MAP_WAIT_TIMEOUT);
  map.removeLayer('unknown');

  expect(warn.mock.calls).toEqual([
    ['Map error in source test, tile 6/32/31: Could not read the tile'],
    ['Map error: Cannot remove non-existing layer "unknown".'],
  ]);
});

it('rebuilds the trail source after a failed update', async () => {
  let trail = new TrailStore(new FakeClient());
  for (let seconds of [0, 1, 2]) applyTrailSample(trail, seconds);
  let { source } = await renderTrail(trail, new SettingsStore());
  let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
  let error = new Error('worker update failed');
  vi.spyOn(source, 'updateData').mockImplementationOnce(async () => {
    source.fire(new ErrorEvent(error));
  });

  applyTrailSample(trail, 3);

  await vi.waitFor(async () => {
    expect(await source.getData()).toEqual(trail.segments.featureCollection());
  }, MAP_WAIT_TIMEOUT);
  expect(trail.segments.featureCollection().features).toHaveLength(3);
  expect(warn.mock.calls).toEqual([
    ['Map error in source trail: worker update failed'],
    ['Trail source update failed. Rebuilding the source.', error],
  ]);
});

/** Renders the trail with the current value of `settings`, as the root layout does. */
async function renderTrail(trail: TrailStore, settings: SettingsStore) {
  let mapState = new MapState();
  await render(MapComponent, {
    ...mapProps(mapState),
    trail,
    get settings() {
      return settings.current;
    },
  });
  await vi.waitFor(() => expect(mapState.map?.getLayer('trail')).toBeDefined(), MAP_WAIT_TIMEOUT);
  let map = mapState.map!;
  let source = map.getSource<GeoJSONSource>('trail')!;
  await vi.waitFor(async () => {
    let data = await source.getData();
    expect(data.type === 'FeatureCollection' && data.features).toHaveLength(2);
  }, MAP_WAIT_TIMEOUT);
  return { map, source };
}

function applyTrailColorMode(settings: SettingsStore, trailColorMode: TrailColorMode) {
  settings.apply({ topic: 'settings', value: settingsFixture({ trailColorMode }) });
}

it('recolours the whole trail without a data change when the colour mode changes', async () => {
  let trail = new TrailStore(new FakeClient());
  for (let seconds of [0, 1, 2]) applyTrailSample(trail, seconds);
  let settings = new SettingsStore();
  let { map, source } = await renderTrail(trail, settings);
  expect(map.getPaintProperty('trail', 'line-color')).toEqual(trailColor('relativeVario', trail));
  let setData = vi.spyOn(source, 'setData');
  let updateData = vi.spyOn(source, 'updateData');

  applyTrailColorMode(settings, 'altitude');

  await vi.waitFor(() => {
    expect(map.getPaintProperty('trail', 'line-color')).toEqual(trailColor('altitude', trail));
  }, MAP_WAIT_TIMEOUT);
  expect(setData).not.toHaveBeenCalled();
  expect(updateData).not.toHaveBeenCalled();
});

it('recolours the older trail segments after a new maximum altitude', async () => {
  let trail = new TrailStore(new FakeClient());
  for (let seconds of [0, 1, 2]) applyTrailSample(trail, seconds);
  let settings = new SettingsStore();
  applyTrailColorMode(settings, 'altitude');
  let { map } = await renderTrail(trail, settings);

  applyTrailSample(trail, 3, 1_500);

  let maxima = { maxAltitudeMslMeters: 1_500, maxAltitudeAglMeters: 800 };
  await vi.waitFor(() => {
    expect(map.getPaintProperty('trail', 'line-color')).toEqual(trailColor('altitude', maxima));
  }, MAP_WAIT_TIMEOUT);
});

it('moves the whole trail by the drift translation', async () => {
  let trail = new TrailStore(new FakeClient());
  let wind = { directionDegrees: 270, speedMetersPerSecond: 10, stale: false };
  let derived = { ...EMPTY_DERIVED_INSTRUMENTS, wind };
  trail.apply({ topic: 'settings', value: settingsFixture({ trailDriftCompensation: true }) });
  trail.apply({ topic: 'instruments', value: instrumentsFixture({ derived }) });
  for (let seconds of [0, 1, 2]) applyTrailSample(trail, seconds);
  let { map } = await renderTrail(trail, new SettingsStore());
  let before = trail.translation!;
  for (let layer of ['trail-halo', 'trail']) {
    expect(map.getPaintProperty(layer, 'line-translate')).toEqual(trailTranslate(before));
  }

  applyTrailSample(trail, 3);

  expect(trail.translation!.eastMeters - before.eastMeters).toBeCloseTo(10);
  await vi.waitFor(() => {
    for (let layer of ['trail-halo', 'trail']) {
      expect(map.getPaintProperty(layer, 'line-translate')).toEqual(
        trailTranslate(trail.translation),
      );
    }
  }, MAP_WAIT_TIMEOUT);
});

it('renders trail segments that are shorter than a pixel', async () => {
  let trail = new TrailStore(new FakeClient());
  for (let seconds = 0; seconds <= 10; seconds++) applyTrailSample(trail, seconds);
  let mapState = new MapState();
  await render(MapComponent, { ...mapProps(mapState), trail });
  await vi.waitFor(() => expect(mapState.map?.getLayer('trail')).toBeDefined(), MAP_WAIT_TIMEOUT);
  let map = mapState.map!;

  map.jumpTo({ center: [6.18, 50.8215], zoom: 8 });
  await map.once('idle');

  let ids = map.queryRenderedFeatures({ layers: ['trail'] }).map(({ id }) => id);
  expect(new Set(ids).size).toBe(10);
});

it('publishes the map and camera values through the shared map state', async () => {
  let mapState = new MapState();
  await render(MapComponent, {
    ...mapProps(mapState),
    instruments,
  });
  await vi.waitFor(() => {
    expect(mapState.map).toBeDefined();
  }, MAP_WAIT_TIMEOUT);
  let map = mapState.map!;

  map.jumpTo({ center: [7, 51], zoom: 9, bearing: 15, pitch: 20 });

  await vi.waitFor(() => {
    expect(mapState.center).toEqual({ lng: 7, lat: 51 });
    expect(mapState.zoom).toBe(9);
    expect(mapState.bearing).toBe(15);
    expect(mapState.pitch).toBe(20);
  }, MAP_WAIT_TIMEOUT);
});

it('does not show the built-in attribution control', async () => {
  await renderMap({ generation: 0, sources: [] });

  expect(document.querySelector('.maplibregl-ctrl-attrib')).toBeNull();
});

it('returns to follow mode without a position and follows the next position', async () => {
  let mapState = new MapState();
  let traffic = new TrafficStore();
  let view = await render(MapComponent, {
    ...mapProps(mapState),
    instruments,
    traffic,
  });
  await vi.waitFor(() => {
    expect(mapState.map).toBeDefined();
  }, MAP_WAIT_TIMEOUT);
  let map = mapState.map!;
  await vi.waitFor(() => {
    expect(map.isStyleLoaded()).toBe(true);
    expect(map.hasImage('updraft-sdf:glider')).toBe(true);
  }, MAP_WAIT_TIMEOUT);
  let initialCenter = map.getCenter().toArray();

  map.fire('dragstart', { originalEvent: new MouseEvent('mousedown') });
  expect(mapState.followMode).toBe(false);
  let returnButton = page.getByRole('button', { name: 'Return to position' });
  await expect.element(returnButton).toBeVisible();

  let button = document.querySelector<HTMLButtonElement>('button[aria-label="Return to position"]');
  if (!button) throw new Error('Return to position button is not available');
  button.click();
  expect(mapState.followMode).toBe(true);
  await expect.element(returnButton).not.toBeInTheDocument();
  expect(map.getCenter().toArray()).toEqual(initialCenter);

  map.jumpTo({ zoom: 9, bearing: 15, pitch: 20 });
  await view.rerender({
    instruments: positionInstruments,
    mapState,
    traffic,
    airspace: { generation: 0, sources: [] },
    testMode: true,
  });
  await vi.waitFor(() => {
    expect(map.getCenter().toArray()).toEqual([
      expect.closeTo(positionInstruments.gps.position.longitudeDegrees, 6),
      expect.closeTo(positionInstruments.gps.position.latitudeDegrees, 6),
    ]);
    expect(map.getZoom()).toBe(9);
    expect(map.getBearing()).toBe(15);
    expect(map.getPitch()).toBe(20);
  }, MAP_WAIT_TIMEOUT);

  await view.rerender({
    instruments,
    mapState,
    traffic,
    airspace: { generation: 0, sources: [] },
    testMode: true,
  });
  await vi.waitFor(() => {
    expect(map.getLayer('ownship-symbol')).toBeUndefined();
  }, MAP_WAIT_TIMEOUT);
});

it('updates the camera and ownship only when their values change', async () => {
  let { map, mapState, view } = await renderLoadedMap(positionInstruments);
  await vi.waitFor(() => expect(map.getLayer('ownship-symbol')).toBeDefined(), MAP_WAIT_TIMEOUT);
  await useFakeFrames();
  let camera = vi.spyOn(map, 'jumpTo');
  let ownship = vi.spyOn(OwnshipLayer.prototype, 'move');

  let updated = structuredClone(positionInstruments);
  updated.gps.altitudeMeters += 10;
  await view.rerender({ instruments: updated });
  await vi.advanceTimersByTimeAsync(100);
  expect(camera).not.toHaveBeenCalled();
  expect(ownship).not.toHaveBeenCalled();

  updated = structuredClone(updated);
  updated.gps.trackDegrees = 180;
  await view.rerender({ instruments: updated });
  await vi.advanceTimersByTimeAsync(100);
  expect(camera).not.toHaveBeenCalled();
  expect(ownship).toHaveBeenCalledExactlyOnceWith(updated.gps.position, 180);

  for (let coordinate of ['latitudeDegrees', 'longitudeDegrees'] as const) {
    camera.mockClear();
    ownship.mockClear();
    updated = structuredClone(updated);
    updated.gps.position[coordinate] += 0.01;
    await view.rerender({ instruments: updated });
    await vi.advanceTimersByTimeAsync(100);
    let center = [updated.gps.position.longitudeDegrees, updated.gps.position.latitudeDegrees];
    expect(camera).toHaveBeenCalledExactlyOnceWith({ center });
    expect(ownship).toHaveBeenCalledExactlyOnceWith(updated.gps.position, 180);
  }

  camera.mockClear();
  ownship.mockClear();
  map.fire('dragstart', { originalEvent: new MouseEvent('mousedown') });
  map.jumpTo({ center: [7, 51] });
  camera.mockClear();
  await view.rerender({ instruments: structuredClone(updated) });
  await vi.advanceTimersByTimeAsync(100);
  expect(mapState.followMode).toBe(false);
  expect(camera).not.toHaveBeenCalled();
  expect(ownship).not.toHaveBeenCalled();
});

it('follows the dead-reckoned ownship position for 1.5 seconds', async () => {
  let { map, view } = await renderLoadedMap();
  await useFakeFrames();
  await view.rerender({ instruments: movingInstruments });
  await vi.advanceTimersByTimeAsync(20);
  let ownship = vi.spyOn(OwnshipLayer.prototype, 'move');

  // Fake frames run every 16 milliseconds after the receive time.
  await vi.advanceTimersByTimeAsync(476);
  expectCenter(map, reckonedCenter(0.496));

  await vi.advanceTimersByTimeAsync(1500);
  expectCenter(map, reckonedCenter(1.5));
  let [longitude, latitude] = reckonedCenter(1.5);
  let [position, track] = ownship.mock.lastCall!;
  expect(position.longitudeDegrees).toBeCloseTo(longitude, 9);
  expect(position.latitudeDegrees).toBeCloseTo(latitude, 9);
  expect(track).toBeCloseTo(120, 9);

  let camera = vi.spyOn(map, 'jumpTo');
  ownship.mockClear();
  await vi.advanceTimersByTimeAsync(1000);
  expect(camera).not.toHaveBeenCalled();
  expect(ownship).not.toHaveBeenCalled();
});

it('keeps the received ownship position without dead reckoning', async () => {
  let { map, view } = await renderLoadedMap();
  await view.rerender({ settings: settingsFixture({ ownshipDeadReckoning: false }) });
  await useFakeFrames();
  await view.rerender({ instruments: movingInstruments });
  await vi.advanceTimersByTimeAsync(2000);

  let { position } = movingInstruments.gps;
  expectCenter(map, [position.longitudeDegrees, position.latitudeDegrees]);
});

it.each<[string, Partial<ReplayStatus>]>([
  ['is paused', { playback: 'paused' }],
  ['seeks', { seek: { target: 60_000, percent: 0 } }],
])('keeps the received position while a replay %s and then continues', async (_, change) => {
  let { map, view } = await renderLoadedMap();
  let replay: ReplayStatus = {
    fileName: '',
    unixMilliseconds: 0,
    seek: null,
    playback: 'playing',
    speed: 1,
  };
  await view.rerender({ replay });
  await useFakeFrames();
  await view.rerender({ instruments: movingInstruments });
  // Fake frames run every 16 milliseconds after the receive time.
  await vi.advanceTimersByTimeAsync(496);
  expectCenter(map, reckonedCenter(0.496));

  await view.rerender({ replay: { ...replay, ...change } });
  await vi.advanceTimersByTimeAsync(4800);
  expectCenter(map, reckonedCenter(0));

  await view.rerender({ replay });
  await vi.advanceTimersByTimeAsync(496);
  expectCenter(map, reckonedCenter(0.992));
});

it('moves only to received positions while a replay is faster than the flight', async () => {
  let { map, view } = await renderLoadedMap();
  let replay: ReplayStatus = {
    fileName: '',
    unixMilliseconds: 0,
    seek: null,
    playback: 'playing',
    speed: 2,
  };
  await useFakeFrames();
  await view.rerender({ replay });
  await view.rerender({ instruments: movingInstruments });
  await vi.advanceTimersByTimeAsync(800);
  expectCenter(map, reckonedCenter(0));

  await view.rerender({ replay: { ...replay, speed: 1 } });
  await vi.advanceTimersByTimeAsync(496);
  // The map renders each second fake frame.
  expectCenter(map, reckonedCenter(0.48));
});

it('keeps the map moving between the positions of a fast replay', async () => {
  let { map, view } = await renderLoadedMap(positionInstruments);
  let replay: ReplayStatus = {
    fileName: '',
    unixMilliseconds: 0,
    seek: null,
    playback: 'playing',
    speed: 2,
  };
  await useFakeFrames();
  await view.rerender({ replay });
  let moving: boolean[] = [];
  map.on('render', () => moving.push(map.isMoving()));

  // At 2x, a position of each second arrives after 500 milliseconds.
  let updated = structuredClone(movingInstruments);
  for (let step = 0; step < 4; step++) {
    updated = structuredClone(updated);
    updated.gps.position.longitudeDegrees += 0.0004;
    await view.rerender({ instruments: updated });
    await vi.advanceTimersByTimeAsync(496);
  }
  // The first frame renders the new properties, before the camera follows the first position.
  expect(moving.length).toBeGreaterThan(50);
  expect(moving.slice(1)).not.toContain(false);

  await view.rerender({ replay: { ...replay, playback: 'paused' } });
  await vi.advanceTimersByTimeAsync(1000);
  expect(map.isMoving()).toBe(false);
  expectCenter(map, [updated.gps.position.longitudeDegrees, updated.gps.position.latitudeDegrees]);
});

it('moves the symbol immediately after a position that arrived during a pause', async () => {
  let { map, view } = await renderLoadedMap();
  let replay: ReplayStatus = {
    fileName: '',
    unixMilliseconds: 0,
    seek: null,
    playback: 'paused',
    speed: 1,
  };
  await useFakeFrames();
  await view.rerender({ replay });
  await vi.advanceTimersByTimeAsync(4800);
  await view.rerender({ instruments: movingInstruments });
  await vi.advanceTimersByTimeAsync(800);
  expectCenter(map, reckonedCenter(0));

  await view.rerender({ replay: { ...replay, playback: 'playing' } });
  await vi.advanceTimersByTimeAsync(496);
  expectCenter(map, reckonedCenter(0.496));
});

it('removes the traffic of the previous mode and keeps the order of the layers', async () => {
  let traffic = new TrafficStore();
  let snapshot = (value: PublishedTrafficTarget[]) =>
    traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value } });
  snapshot([trafficTarget('ABC123')]);
  let { map, view } = await renderLoadedMap(positionInstruments, traffic);
  let source = () => map.getSource<GeoJSONSource>('traffic');
  let features = async () => ((await source()?.getData()) as GeoJSON.FeatureCollection)?.features;
  await vi.waitFor(async () => expect(await features()).toHaveLength(1), MAP_WAIT_TIMEOUT);
  let layers = map.getLayersOrder();
  let previous = source();

  snapshot([]);
  await view.rerender({ modeNumber: 2 });

  await vi.waitFor(() => expect(map.getLayersOrder()).toEqual(layers), MAP_WAIT_TIMEOUT);
  expect(source()).not.toBe(previous);
  expect(await features()).toEqual([]);
});

it('shows the layers of the next mode when the flight track goes away with the mode', async () => {
  let { map, mapState, view } = await renderLoadedMap(positionInstruments);
  mapState.flightTrack = new FlightTrack(
    { serverUnixMilliseconds: 100_000, parts: [[weglideTrackPoint(0), weglideTrackPoint(100)]] },
    0,
  );
  await vi.waitFor(() => expect(map.getLayer('flight-route')).toBeDefined(), MAP_WAIT_TIMEOUT);

  let changed = view.rerender({ modeNumber: 2 });
  mapState.flightTrack = undefined;
  await changed;
  await vi.waitFor(() => {
    expect(map.getLayer('ownship-symbol')).toBeDefined();
    expect(map.getLayer('flight-route')).toBeUndefined();
  }, MAP_WAIT_TIMEOUT);
});

it('keeps the order of the flight, target, task, and airspace layers that appear late', async () => {
  let { map, mapState, view } = await renderLoadedMap(positionInstruments);
  let layers = [
    'distance-circles-line',
    'airspace-outline',
    'task-zone-fill',
    'task-zone-outline',
    'task-preview-removed',
    'task-route-line',
    'task-preview-added',
    'navigation-target-marker',
    'navigation-course-line',
    'flight-route-hours',
    'selected-traffic-line',
    'traffic-trail',
    'trail-halo',
    'trail-engine-icons',
    'distance-circle-labels',
    'selected-traffic-ring',
    'traffic-hit',
    'traffic-urgent-directional',
    'selected-traffic-label',
    'ownship-symbol',
    'task-leg-labels',
    'task-leg-dots',
    'task-point-names',
    'task-point-ring',
    'task-point-circles',
    'task-point-symbols',
  ];
  let order = () => map.getLayersOrder().filter((id) => layers.includes(id));
  let navigation = waypointNavigation('Aachen');
  let { target } = navigation;
  let taskPoints = [
    { id: 0, target },
    { id: 1, target: { ...target, latitudeDegrees: 51 } },
  ];

  let track = { serverUnixMilliseconds: 0, parts: [[weglideTrackPoint(0)]] };
  mapState.flightTrack = new FlightTrack(track, 0);
  mapState.showLegDots = true;
  await view.rerender({ navigation });
  await view.rerender({ taskPoints, taskZones: RACING_ZONES });
  await view.rerender({ showTaskLabels: true });
  await view.rerender({
    airspace: {
      generation: 1,
      sources: [{ type: 'active', sourceName: 'rheinland.txt', airspaceCount: 2 }],
    },
    testAirspaceData: AIRSPACE_BROWSER_FIXTURE,
  });
  await vi.waitFor(() => expect(order()).toEqual(layers), MAP_WAIT_TIMEOUT);

  // The route in flight has the place of the route through the centers.
  let targets: Position[] = [
    [6, 51],
    [6, 52],
  ];
  let { route } = aatRoute(targets, [2]);
  await view.rerender({ showTaskLabels: false, routeInFlight: route });
  await view.rerender({
    waypoints: {
      generation: 1,
      sources: [{ type: 'active', sourceName: 'waypoints.cup', waypointCount: 0, warnings: [] }],
    },
    testWaypointData: { type: 'FeatureCollection', features: [] },
  });
  let layersInFlight = [
    'task-zone-outline',
    'equal-distance-lines',
    'route-in-flight-line',
    'task-target-marks',
    'navigation-target-marker',
    'waypoint-labels',
    'selected-target-ring',
    'large-target-marks',
    'manual-target-locks',
    'traffic-fixed',
  ];
  let orderInFlight = () => map.getLayersOrder().filter((id) => layersInFlight.includes(id));
  await vi.waitFor(() => expect(orderInFlight()).toEqual(layersInFlight), MAP_WAIT_TIMEOUT);
  await view.rerender({ showTaskLabels: true });
  await vi.waitFor(() => expect(order()).toEqual(layers), MAP_WAIT_TIMEOUT);

  mapState.weatherImages = { satellite: null, rain: null };
  let weatherLayers = ['distance-circles-line', 'distance-circle-labels', 'ownship-symbol'];
  await vi.waitFor(() => expect(order()).toEqual(weatherLayers), MAP_WAIT_TIMEOUT);
  mapState.weatherImages = undefined;
  await vi.waitFor(() => expect(order()).toEqual(layers), MAP_WAIT_TIMEOUT);
});

it('draws the zones of the task', async () => {
  let { map, view } = await renderLoadedMap();
  let { target } = waypointNavigation('Aachen');
  let places: Position[] = [
    [6, 50],
    [7, 50],
    [7, 51],
  ];
  let taskPoints = places.map(([longitudeDegrees, latitudeDegrees], id) => ({
    id,
    target: { ...target, latitudeDegrees, longitudeDegrees },
  }));
  await view.rerender({ taskPoints, taskZones: RACING_ZONES });

  let source = await vi.waitUntil(() => map.getSource<GeoJSONSource>('task-zones'));
  let marks = { selectedId: null, nextId: null };
  expect(await source.getData()).toEqual(zoneFeatures(taskPoints, RACING_ZONES, marks));
});

it('marks the zone of the next point outside of the task editor', async () => {
  let { map, view } = await renderLoadedMap();
  let { target } = waypointNavigation('Aachen');
  let taskPoints = [0, 1, 2].map((id) => ({ id, target: { ...target, latitudeDegrees: 50 + id } }));
  await view.rerender({ taskPoints, taskZones: RACING_ZONES, nextTaskPointId: 1 });
  let source = await vi.waitUntil(() => map.getSource<GeoJSONSource>('task-zones'));
  let marked = async () => {
    let { features } = (await source.getData()) as FeatureCollection;
    return features.map(({ properties }) => properties!.next);
  };
  await vi.waitFor(async () => expect(await marked()).toEqual([false, true, false]));

  await view.rerender({ showTaskLabels: true });
  await vi.waitFor(async () => expect(await marked()).toEqual([false, false, false]));
});

/** Returns the route in flight of an AAT with two areas. The glider is on the way to the first one. */
function aatRoute(targets: Position[], manualTargets: number[] = []) {
  let { target } = waypointNavigation('Aachen');
  let points = [0, 1, 2, 3].map((id) => ({
    id,
    target: { ...target, latitudeDegrees: 50 + id, longitudeDegrees: 6 },
  }));
  let task = publishedTaskFixture({ points, target: 1, rules: AAT_RULES, zones: AAT_ZONES });
  let places = [[6, 50], ...targets, [6, 53]];
  let route = places.map(([longitudeDegrees, latitudeDegrees]) => ({
    longitudeDegrees,
    latitudeDegrees,
  }));
  let values = taskValuesFixture({ route, manualTargets });
  return { task, places, route: routeInFlight(task, values) };
}

it('draws the route in flight instead of the route through the centers', async () => {
  let { map, view } = await renderLoadedMap();
  let first = [
    [6.1, 51],
    [6.2, 52],
  ];
  let { task, places, route } = aatRoute(first);
  let navigation: Navigation = { ...waypointNavigation('Aachen'), target: { type: 'task' } };
  let props = { taskPoints: task.points, taskZones: task.zones, navigation, routeInFlight: route };
  await view.rerender(props);
  let data = async (id: string) => {
    let source = await vi.waitUntil(() => map.getSource<GeoJSONSource>(id));
    return ((await source.getData()) as LineString).coordinates;
  };
  let marks = async () => {
    let source = await vi.waitUntil(() => map.getSource<GeoJSONSource>('task-targets'));
    let { features } = (await source.getData()) as FeatureCollection<Point>;
    return features.map(({ geometry }) => geometry.coordinates);
  };
  expect(await data('route-in-flight')).toEqual(places);
  expect(await marks()).toEqual([first[1]]);
  expect(map.getSource('task-route')).toBeUndefined();

  let moved = aatRoute([first[0], [6.3, 52]]);
  await view.rerender({ routeInFlight: moved.route });
  await vi.waitFor(async () => expect(await data('route-in-flight')).toEqual(moved.places));

  // The next target gets a mark while another target has the marker.
  await view.rerender({ navigation: waypointNavigation('Aachen') });
  await vi.waitFor(async () => expect(await marks()).toEqual(moved.places.slice(1, 3)));

  await view.rerender({ showTaskLabels: true });
  await vi.waitFor(() => expect(map.getSource('route-in-flight')).toBeUndefined());
  expect(await data('task-route')).toEqual([0, 1, 2, 3].map((index) => [6, 50 + index]));
});

it('reports the visible area only in normal mode', async () => {
  let client = new FakeClient();
  let setViewport = vi.spyOn(client, 'setTrafficViewport');
  let mapState = new MapState();
  let props = { ...mapProps(mapState), client, modeNumber: 0 };
  let view = await render(MapComponent, props);
  await vi.waitFor(() => expect(mapState.map).toBeDefined(), MAP_WAIT_TIMEOUT);
  expect(setViewport).not.toHaveBeenCalled();

  await view.rerender({ modeNumber: 1 });
  expect(setViewport).toHaveBeenCalledTimes(1);

  let replay: ReplayStatus = {
    fileName: '',
    unixMilliseconds: 0,
    seek: null,
    playback: 'playing',
    speed: 1,
  };
  await view.rerender({ modeNumber: 2, replay });
  expect(setViewport).toHaveBeenCalledTimes(1);

  await view.rerender({ modeNumber: 3, replay: null });
  expect(setViewport).toHaveBeenCalledTimes(2);
});

it('eases to the ownship over 300 milliseconds when it returns to position', async () => {
  let { map, mapState } = await renderLoadedMap(positionInstruments);
  let position = positionInstruments.gps.position;
  let target: [number, number] = [position.longitudeDegrees, position.latitudeDegrees];
  await vi.waitFor(() => expectCenter(map, target), MAP_WAIT_TIMEOUT);
  map.fire('dragstart', { originalEvent: new MouseEvent('mousedown') });
  map.jumpTo({ center: [7, 51] });
  let returnButton = page.getByRole('button', { name: 'Return to position' });
  await expect.element(returnButton).toBeVisible();
  await useFakeFrames();

  returnButton.element().dispatchEvent(new MouseEvent('click', { bubbles: true }));
  expect(mapState.followMode).toBe(true);

  // The ease moves a cubic ease-out fraction of the way at the frame after 144 milliseconds.
  await vi.advanceTimersByTimeAsync(144);
  let eased = 1 - (1 - 144 / 300) ** 3;
  expectCenter(map, [7 + (target[0] - 7) * eased, 51 + (target[1] - 51) * eased]);

  await vi.advanceTimersByTimeAsync(200);
  expectCenter(map, target);
});

it('suspends follow mode and resumes it with the return ease', async () => {
  let { map, mapState } = await renderLoadedMap(positionInstruments);
  let position = positionInstruments.gps.position;
  let target: [number, number] = [position.longitudeDegrees, position.latitudeDegrees];
  await vi.waitFor(() => expectCenter(map, target), MAP_WAIT_TIMEOUT);
  let returnButton = page.getByRole('button', { name: 'Return to position' });

  mapState.suspendFollow();
  mapState.suspendFollow();
  expect(mapState.followMode).toBe(false);
  map.jumpTo({ center: [7, 51] });
  await useFakeFrames();
  await vi.advanceTimersByTimeAsync(96);
  expectCenter(map, [7, 51]);
  await expect.element(returnButton).not.toBeInTheDocument();

  mapState.resumeFollow();
  expect(mapState.followMode).toBe(true);
  await vi.advanceTimersByTimeAsync(144);
  let eased = 1 - (1 - 144 / 300) ** 3;
  expectCenter(map, [7 + (target[0] - 7) * eased, 51 + (target[1] - 51) * eased]);

  await vi.advanceTimersByTimeAsync(200);
  expectCenter(map, target);
});

it('does not resume follow mode after a drag during the suspension', async () => {
  let { map, mapState } = await renderLoadedMap(positionInstruments);
  let returnButton = page.getByRole('button', { name: 'Return to position' });

  mapState.suspendFollow();
  map.fire('dragstart', { originalEvent: new MouseEvent('mousedown') });
  mapState.suspendFollow();
  await expect.element(returnButton).not.toBeInTheDocument();

  mapState.resumeFollow();
  expect(mapState.followMode).toBe(false);
  await expect.element(returnButton).toBeVisible();
});

it('keeps manual mode through a suspension', async () => {
  let { map, mapState } = await renderLoadedMap(positionInstruments);
  map.fire('dragstart', { originalEvent: new MouseEvent('mousedown') });

  mapState.resumeFollow();
  expect(mapState.followMode).toBe(false);

  mapState.suspendFollow();
  mapState.resumeFollow();
  expect(mapState.followMode).toBe(false);
  await expect.element(page.getByRole('button', { name: 'Return to position' })).toBeVisible();
});

it('keeps following during zoom and rotation and stops for a drag', async () => {
  let { map, mapState } = await renderLoadedMap(positionInstruments);
  let touch = (identifier: number) => new Touch({ identifier, target: map.getCanvas() });

  for (let originalEvent of [new WheelEvent('wheel'), new MouseEvent('mousedown', { button: 2 })]) {
    map.fire('movestart', { originalEvent });
    expect(mapState.followMode).toBe(true);
  }
  // A pinch zoom also pans with the center of its two touches.
  let pinch = new TouchEvent('touchstart', { touches: [touch(1), touch(2)] });
  map.fire('dragstart', { originalEvent: pinch });
  expect(mapState.followMode).toBe(true);

  for (let originalEvent of [
    new MouseEvent('mousedown'),
    new TouchEvent('touchstart', { touches: [touch(1)] }),
  ]) {
    mapState.followMode = true;
    map.fire('dragstart', { originalEvent });
    expect(mapState.followMode).toBe(false);
  }
});

it('stops following for a drag in a browser without touch events', async () => {
  let { map, mapState } = await renderLoadedMap(positionInstruments);
  vi.stubGlobal('TouchEvent', undefined);
  try {
    map.fire('dragstart', { originalEvent: new MouseEvent('mousedown') });
  } finally {
    vi.unstubAllGlobals();
  }

  expect(mapState.followMode).toBe(false);
});

it('does not cancel a zoom animation while it follows the ownship', async () => {
  let { map, view } = await renderLoadedMap();
  await useFakeFrames();
  await view.rerender({ instruments: movingInstruments });
  await vi.advanceTimersByTimeAsync(20);

  map.zoomTo(13, { duration: 300 });
  await vi.advanceTimersByTimeAsync(100);
  expect(map.isZooming()).toBe(true);

  await vi.advanceTimersByTimeAsync(400);
  expect(map.getZoom()).toBe(13);
  // The last fake frame runs 512 milliseconds after the receive time.
  expectCenter(map, reckonedCenter(0.512));
});

it('zooms around the center while it follows the ownship', async () => {
  let { map, mapState } = await renderLoadedMap(positionInstruments);
  let position = positionInstruments.gps.position;
  let target: [number, number] = [position.longitudeDegrees, position.latitudeDegrees];
  await vi.waitFor(() => expectCenter(map, target), MAP_WAIT_TIMEOUT);
  let touchZoom = vi.spyOn(map.touchZoomRotate, 'enable');
  await useFakeFrames();
  // At time 0, MapLibre takes the event for a trackpad zoom, which ends after 200 ms of real time.
  await vi.advanceTimersByTimeAsync(16);

  let canvas = map.getCanvas();
  let { left, top } = canvas.getBoundingClientRect();
  canvas.dispatchEvent(
    new WheelEvent('wheel', { deltaY: -200, clientX: left + 10, clientY: top + 10, bubbles: true }),
  );
  await vi.advanceTimersByTimeAsync(48);
  expect(map.isZooming()).toBe(true);
  expect(map.getZoom()).not.toBe(11);
  expectCenter(map, target);

  mapState.followMode = false;
  await vi.advanceTimersByTimeAsync(16);
  expect(touchZoom).toHaveBeenLastCalledWith(undefined);
  mapState.followMode = true;
  await vi.advanceTimersByTimeAsync(16);
  expect(touchZoom).toHaveBeenLastCalledWith({ around: 'center' });
});

it('follows the ownship during a scroll zoom', async () => {
  let { map, view } = await renderLoadedMap();
  await useFakeFrames();
  await view.rerender({ instruments: movingInstruments });
  await vi.advanceTimersByTimeAsync(16);

  map.getCanvas().dispatchEvent(new WheelEvent('wheel', { deltaY: -200, bubbles: true }));
  await vi.advanceTimersByTimeAsync(96);
  expect(map.isZooming()).toBe(true);
  expect(map.getZoom()).toBeGreaterThan(11);
  expectCenter(map, reckonedCenter(0.112));
});

it('follows the ownship during a pinch zoom', async () => {
  let { map, view } = await renderLoadedMap();
  await useFakeFrames();
  await view.rerender({ instruments: movingInstruments });
  await vi.advanceTimersByTimeAsync(16);

  let canvas = map.getCanvas();
  let { left, top } = canvas.getBoundingClientRect();
  function dispatchTouches(type: string, xs: number[]) {
    let touches = xs.map(
      (x, identifier) =>
        new Touch({ identifier, target: canvas, clientX: left + x, clientY: top + 50 }),
    );
    canvas.dispatchEvent(
      new TouchEvent(type, { touches, targetTouches: touches, bubbles: true, cancelable: true }),
    );
  }

  dispatchTouches('touchstart', [60, 100]);
  for (let step = 1; step <= 5; step++) {
    dispatchTouches('touchmove', [60 + step * 2, 100 + step * 12]);
    await vi.advanceTimersByTimeAsync(16);
  }
  expect(map.isZooming()).toBe(true);
  // The distance of the touches grows from 40 to 90 pixels.
  expect(map.getZoom()).toBeCloseTo(11 + Math.log2(90 / 40), 9);
  expectCenter(map, reckonedCenter(0.096));

  dispatchTouches('touchend', []);
});

it('follows the ownship while a pointer is down and stops for the drag', async () => {
  let { map, mapState, view } = await renderLoadedMap();
  await useFakeFrames();
  await view.rerender({ instruments: movingInstruments });
  await vi.advanceTimersByTimeAsync(16);

  let canvas = map.getCanvas();
  let { left, top } = canvas.getBoundingClientRect();
  let mouse = { clientX: left + 50, clientY: top + 50, buttons: 1, bubbles: true };
  canvas.dispatchEvent(new PointerEvent('pointerdown', { ...mouse, pointerId: 1 }));
  canvas.dispatchEvent(new MouseEvent('mousedown', mouse));
  await vi.advanceTimersByTimeAsync(480);
  expectCenter(map, reckonedCenter(0.496));

  canvas.dispatchEvent(new MouseEvent('mousemove', { ...mouse, clientX: left + 80 }));
  await vi.advanceTimersByTimeAsync(32);
  expect(map.isMoving()).toBe(true);
  expect(mapState.followMode).toBe(false);
  expect(map.getCenter().lng).toBeLessThan(reckonedCenter(0.496)[0]);

  canvas.dispatchEvent(new PointerEvent('pointerup', { ...mouse, buttons: 0, pointerId: 1 }));
  canvas.dispatchEvent(new MouseEvent('mouseup', { ...mouse, buttons: 0 }));
});

it('keeps the dead-reckoned ownship when the position becomes stale', async () => {
  let { map, view } = await renderLoadedMap();
  await useFakeFrames();
  await view.rerender({ instruments: movingInstruments });
  await vi.advanceTimersByTimeAsync(2000);
  expectCenter(map, reckonedCenter(1.5));
  let ownship = vi.spyOn(OwnshipLayer.prototype, 'move');

  let stale = structuredClone(movingInstruments);
  stale.gps.stale = true;
  await view.rerender({ instruments: stale });
  await vi.advanceTimersByTimeAsync(100);
  expectCenter(map, reckonedCenter(1.5));
  expect(ownship).not.toHaveBeenCalled();
});

it('centers the ownship again after a camera movement ends', async () => {
  let { map } = await renderLoadedMap(positionInstruments);
  let position = positionInstruments.gps.position;
  let target: [number, number] = [position.longitudeDegrees, position.latitudeDegrees];
  await vi.waitFor(() => expectCenter(map, target), MAP_WAIT_TIMEOUT);
  await useFakeFrames();

  map.zoomTo(12, { duration: 200, around: [7, 51] });
  await vi.advanceTimersByTimeAsync(400);
  expect(map.getZoom()).toBe(12);
  expectCenter(map, target);
});
