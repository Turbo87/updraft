import type { Map as MapLibreMap } from 'maplibre-gl';
import type { WeatherTile } from '#lib/client/index.js';

import { MercatorCoordinate } from 'maplibre-gl';
import { afterEach, expect, it, onTestFinished, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';

import { gpsFixture, instrumentsFixture } from '#lib/instruments.fixture.js';
import { MapState } from '#lib/map-state.svelte.js';
import { MAP_WAIT_TIMEOUT, mapProps } from './map.fixture';
import MapComponent from './Map.svelte';

/** The two tiles at the position of the ownship and west of it. */
const TILES: WeatherTile[] = [
  { zoom: 7, x: 66, y: 43 },
  { zoom: 7, x: 65, y: 43 },
];
const OLD = { unixMilliseconds: 600_000, tiles: TILES };
const NEW = { unixMilliseconds: 1_200_000, tiles: TILES };
/** Two blocks of the radar file. */
const BLOCKS: WeatherTile[] = [
  { zoom: 0, x: 2, y: 4 },
  { zoom: 0, x: 3, y: 5 },
];

afterEach(() => vi.restoreAllMocks());

async function solidTile(color: string, size = 8): Promise<Response> {
  let canvas = new OffscreenCanvas(size, size);
  let context = canvas.getContext('2d')!;
  context.fillStyle = color;
  context.fillRect(0, 0, size, size);
  return new Response(await canvas.convertToBlob());
}

/** Waits until the map has loaded all tiles, also if it is idle already. */
async function settle(map: MapLibreMap) {
  map.triggerRepaint();
  await map.once('idle');
}

/** Returns the number of pure red and pure blue pixels in the rendered frame. */
function countPixels(map: MapLibreMap) {
  let { width, height } = map.getCanvas();
  let gl = map.getCanvas().getContext('webgl2')!;
  let pixels = new Uint8Array(width * height * 4);
  gl.readPixels(0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
  let [red, blue] = [0, 0];
  for (let index = 0; index < pixels.length; index += 4) {
    let [r, g, b] = pixels.subarray(index, index + 3);
    if (r === 255 && g === 0 && b === 0) red++;
    if (r === 0 && g === 0 && b === 255) blue++;
  }
  return { red, blue };
}

it.each([
  ['loads', () => solidTile('blue')],
  ['fails', async () => new Response(null, { status: 404 })],
])('changes all tiles in one frame after the last one %s', async (_, lastAnswer) => {
  let lastTile = Promise.withResolvers<Response>();
  vi.spyOn(window, 'fetch').mockImplementation(async (input) => {
    let url = input instanceof Request ? input.url : String(input);
    if (url.includes(`/${OLD.unixMilliseconds}/`)) return solidTile('red');
    return url.endsWith('/65/43')
      ? lastTile.promise.then((tile) => tile.clone())
      : solidTile('blue');
  });
  vi.spyOn(console, 'warn').mockImplementation(() => {});
  let mapState = new MapState();
  mapState.zoom = 6;
  mapState.weatherImages = { satellite: OLD, rain: null };
  await render(MapComponent, mapProps(mapState));
  await vi.waitFor(() => expect(mapState.map).toBeDefined(), MAP_WAIT_TIMEOUT);
  let map = mapState.map!;
  let frames: ReturnType<typeof countPixels>[] = [];
  map.on('render', () => frames.push(countPixels(map)));
  await vi.waitFor(() => {
    map.triggerRepaint();
    expect(frames.at(-1)?.red).toBeGreaterThan(0);
  }, MAP_WAIT_TIMEOUT);
  await map.once('idle');
  let before = frames.at(-1)!;

  frames = [];
  mapState.weatherImages = { satellite: NEW, rain: null };
  let firstTile = `satellite-${NEW.unixMilliseconds}-7-66-43`;
  await vi.waitFor(() => expect(map.getSource(firstTile)?.loaded()).toBe(true), MAP_WAIT_TIMEOUT);
  for (let count = 0; count < 3; count++) {
    map.triggerRepaint();
    await map.once('render');
  }
  expect(new Set(frames.map(({ red }) => red))).toEqual(new Set([before.red]));

  lastTile.resolve(await lastAnswer());
  await vi.waitFor(() => {
    map.triggerRepaint();
    expect(frames.at(-1)).toEqual({ red: 0, blue: expect.any(Number) });
  }, MAP_WAIT_TIMEOUT);
  expect(frames.at(-1)!.blue).toBeGreaterThan(0);
  // Neither a frame with both colors, nor one without any of them.
  expect(frames.filter(({ red, blue }) => red > 0 === blue > 0)).toEqual([]);
});

it('shows the most detailed tile on top, also when a coarser one loads later', async () => {
  let [near] = TILES;
  let around: WeatherTile = { zoom: 5, x: 16, y: 10 };
  let { fetch } = window;
  vi.spyOn(window, 'fetch').mockImplementation(async (input, init) => {
    let url = input instanceof Request ? input.url : String(input);
    if (!url.includes('/satellite/')) return fetch(input, init);
    return solidTile(url.endsWith('/5/16/10') ? 'blue' : 'red');
  });
  let mapState = new MapState();
  mapState.zoom = 6;
  mapState.weatherImages = { satellite: { ...NEW, tiles: [near] }, rain: null };
  await render(MapComponent, mapProps(mapState));
  await vi.waitFor(() => expect(mapState.map).toBeDefined(), MAP_WAIT_TIMEOUT);
  let map = mapState.map!;
  let frame = { red: 0, blue: 0 };
  map.on('render', () => (frame = countPixels(map)));
  await vi.waitFor(() => {
    map.triggerRepaint();
    expect(frame.red).toBeGreaterThan(0);
  }, MAP_WAIT_TIMEOUT);
  let { red } = frame;

  mapState.weatherImages = { satellite: { ...NEW, tiles: [around, near] }, rain: null };
  await vi.waitFor(() => {
    map.triggerRepaint();
    expect(frame.blue).toBeGreaterThan(0);
  }, MAP_WAIT_TIMEOUT);

  expect(frame.red).toBe(red);
});

it('does not request a satellite tile again after an update of the image', async () => {
  let requests: string[] = [];
  let { fetch } = window;
  vi.spyOn(window, 'fetch').mockImplementation(async (input, init) => {
    let url = input instanceof Request ? input.url : String(input);
    if (!url.includes('/satellite/')) return fetch(input, init);
    requests.push(new URL(url).pathname);
    return solidTile('red');
  });
  let mapState = new MapState();
  mapState.zoom = 6;
  let [first, second] = [
    `/satellite/${NEW.unixMilliseconds}/7/66/43`,
    `/satellite/${NEW.unixMilliseconds}/7/65/43`,
  ];
  mapState.weatherImages = { satellite: { ...NEW, tiles: [{ ...TILES[0] }] }, rain: null };
  await render(MapComponent, mapProps(mapState));
  await vi.waitFor(() => expect(requests).toEqual([first]), MAP_WAIT_TIMEOUT);
  let map = mapState.map!;
  await settle(map);

  mapState.weatherImages = {
    satellite: { ...NEW, tiles: TILES.map((tile) => ({ ...tile })) },
    rain: null,
  };
  await vi.waitFor(() => expect(requests).toContain(second), MAP_WAIT_TIMEOUT);
  await settle(map);
  expect(requests).toEqual([first, second]);
});

it('keeps only the satellite tiles in the visible map', async () => {
  vi.spyOn(window, 'fetch').mockImplementation(async (input) => {
    let url = input instanceof Request ? input.url : String(input);
    return solidTile(url.includes('/satellite/') ? 'red' : 'black');
  });
  vi.spyOn(console, 'warn').mockImplementation(() => {});
  let far: WeatherTile = { zoom: 7, x: 69, y: 43 };
  let mapState = new MapState();
  mapState.zoom = 8;
  mapState.weatherImages = { satellite: { ...NEW, tiles: [TILES[0], far] }, rain: null };
  await render(MapComponent, mapProps(mapState));
  await vi.waitFor(() => expect(mapState.map).toBeDefined(), MAP_WAIT_TIMEOUT);
  let map = mapState.map!;
  let sources = () => Object.keys(map.getStyle().sources).filter((id) => /^satellite-\d/.test(id));
  let id = `satellite-${NEW.unixMilliseconds}-7`;
  await vi.waitFor(() => expect(sources()).toEqual([`${id}-66-43`]), MAP_WAIT_TIMEOUT);

  mapState.followMode = false;
  map.jumpTo({ center: [15.5, 50] });
  await vi.waitFor(() => expect(sources()).toEqual([`${id}-69-43`]), MAP_WAIT_TIMEOUT);

  // A time without a visible tile is ready at once.
  mapState.weatherImages = { satellite: { ...OLD, tiles: [TILES[0]] }, rain: null };
  await vi.waitFor(() => expect(sources()).toEqual([]), MAP_WAIT_TIMEOUT);
  map.jumpTo({ zoom: 4 });
  let old = `satellite-${OLD.unixMilliseconds}-7-66-43`;
  await vi.waitFor(() => expect(sources()).toEqual([old]), MAP_WAIT_TIMEOUT);
});

/** Answers the requests for map tiles of the rain and leaves the other requests alone. */
function mockRainTiles(answer: (url: string) => Promise<Response>) {
  let { fetch } = window;
  vi.spyOn(window, 'fetch').mockImplementation(async (input, init) => {
    let url = input instanceof Request ? input.url : String(input);
    return url.includes('/rain/') ? answer(url) : fetch(input, init);
  });
}

it('changes the rain in one frame after the last map tile loads', async () => {
  let lastTile = Promise.withResolvers<Response>();
  let requests: string[] = [];
  mockRainTiles(async (url) => {
    if (url.includes(`/${OLD.unixMilliseconds}/`)) return solidTile('red');
    requests.push(url);
    return requests.length === 1 ? lastTile.promise : solidTile('blue');
  });
  let mapState = new MapState();
  mapState.zoom = 6;
  mapState.weatherImages = { satellite: null, rain: { ...OLD, tiles: BLOCKS } };
  await render(MapComponent, mapProps(mapState));
  await vi.waitFor(() => expect(mapState.map).toBeDefined(), MAP_WAIT_TIMEOUT);
  let map = mapState.map!;
  let frames: ReturnType<typeof countPixels>[] = [];
  map.on('render', () => frames.push(countPixels(map)));
  await vi.waitFor(() => {
    map.triggerRepaint();
    expect(frames.at(-1)?.red).toBeGreaterThan(0);
  }, MAP_WAIT_TIMEOUT);
  await settle(map);

  frames = [];
  mapState.weatherImages = { satellite: null, rain: { ...NEW, tiles: BLOCKS } };
  await vi.waitFor(() => expect(requests.length).toBeGreaterThan(1), MAP_WAIT_TIMEOUT);
  for (let count = 0; count < 3; count++) {
    map.triggerRepaint();
    await map.once('render');
  }
  expect(frames.filter(({ red, blue }) => red === 0 || blue > 0)).toEqual([]);

  lastTile.resolve(await solidTile('blue'));
  await vi.waitFor(() => {
    map.triggerRepaint();
    expect(frames.at(-1)).toEqual({ red: 0, blue: expect.any(Number) });
  }, MAP_WAIT_TIMEOUT);
  expect(frames.filter(({ red, blue }) => red > 0 === blue > 0)).toEqual([]);
});

it('requests the map tiles of the rain again after more blocks', async () => {
  let blocks = 0;
  mockRainTiles(async () =>
    blocks === 0 ? new Response(null, { status: 404 }) : solidTile(blocks === 1 ? 'red' : 'blue'),
  );
  let mapState = new MapState();
  mapState.zoom = 6;
  mapState.weatherImages = { satellite: null, rain: { ...NEW, tiles: [] } };
  await render(MapComponent, mapProps(mapState));
  await vi.waitFor(() => expect(mapState.map).toBeDefined(), MAP_WAIT_TIMEOUT);
  let map = mapState.map!;
  let frame = { red: 0, blue: 0 };
  map.on('render', () => (frame = countPixels(map)));
  await settle(map);
  expect(frame).toEqual({ red: 0, blue: 0 });

  for (let color of ['red', 'blue'] as const) {
    blocks++;
    mapState.weatherImages = { satellite: null, rain: { ...NEW, tiles: BLOCKS.slice(0, blocks) } };
    await vi.waitFor(() => {
      map.triggerRepaint();
      expect(frame[color]).toBeGreaterThan(0);
    }, MAP_WAIT_TIMEOUT);
  }
  expect(frame.red).toBe(0);
});

it('shows a new time of the rain after its last loading map tile has left the map', async () => {
  let otherTiles = Promise.withResolvers<Response>();
  // All maps of this file share the queue of MapLibre for images, so each request must end.
  onTestFinished(() => otherTiles.resolve(new Response(null, { status: 204 })));
  mockRainTiles(async (url) => {
    if (url.includes(`/${OLD.unixMilliseconds}/`)) return solidTile('red');
    return url.endsWith('/7/66/43') ? solidTile('blue') : otherTiles.promise;
  });
  let mapState = new MapState();
  mapState.zoom = 6;
  mapState.weatherImages = { satellite: null, rain: { ...OLD, tiles: BLOCKS } };
  await render(MapComponent, mapProps(mapState));
  await vi.waitFor(() => expect(mapState.map).toBeDefined(), MAP_WAIT_TIMEOUT);
  let map = mapState.map!;
  let frame = { red: 0, blue: 0 };
  map.on('render', () => (frame = countPixels(map)));
  await vi.waitFor(() => expect(frame.red).toBeGreaterThan(0), MAP_WAIT_TIMEOUT);
  mapState.followMode = false;
  let center = new MercatorCoordinate(66.5 / 128, 43.5 / 128).toLngLat();
  map.jumpTo({ center });

  mapState.weatherImages = { satellite: null, rain: { ...NEW, tiles: BLOCKS } };
  await new Promise((resolve) => setTimeout(resolve, 500));
  expect(frame.blue).toBe(0);
  map.jumpTo({ zoom: 8 });
  await vi.waitFor(() => expect(frame.blue).toBeGreaterThan(0), MAP_WAIT_TIMEOUT);
  expect(frame.red).toBe(0);
});

it('frees the textures of the rain after more blocks', async () => {
  mockRainTiles(() => solidTile('blue', 512));
  let mapState = new MapState();
  mapState.zoom = 6;
  mapState.weatherImages = { satellite: null, rain: { ...NEW, tiles: [] } };
  await render(MapComponent, mapProps(mapState));
  await vi.waitFor(() => expect(mapState.map).toBeDefined(), MAP_WAIT_TIMEOUT);
  let map = mapState.map!;
  await settle(map);
  let gl = map.getCanvas().getContext('webgl2')!;
  let created = vi.spyOn(gl, 'createTexture');
  let update = async (count: number) => {
    let tiles = Array.from({ length: count }, (_, x) => ({ zoom: 0, x, y: 5 }));
    mapState.weatherImages = { satellite: null, rain: { ...NEW, tiles } };
    let shown = () => map.getStyle().layers.filter(({ id }) => id.startsWith('rain-1'));
    let id = `rain-${NEW.unixMilliseconds}-${count}`;
    await vi.waitFor(
      () => expect(shown().map((layer) => layer.id)).toEqual([id]),
      MAP_WAIT_TIMEOUT,
    );
    await settle(map);
  };
  await update(1);
  await update(2);
  created.mockClear();

  await update(3);
  await update(4);

  // The new map tiles use the textures of the previous ones.
  expect(created).not.toHaveBeenCalled();
});

it('keeps the distance circles above images that appear late or change', async () => {
  let { fetch } = window;
  vi.spyOn(window, 'fetch').mockImplementation(async (input, init) => {
    let url = input instanceof Request ? input.url : String(input);
    return /\/(satellite|rain)\//.test(url) ? solidTile('blue') : fetch(input, init);
  });
  let mapState = new MapState();
  mapState.zoom = 6;
  mapState.weatherImages = { satellite: null, rain: null };
  let view = await render(MapComponent, mapProps(mapState));
  let expectImages = (images: string[]) =>
    vi.waitFor(() => {
      let order = mapState.map?.getLayersOrder().filter((id) => !id.includes('anchor'));
      let circles = ['distance-circles-halo', 'distance-circles-line', 'distance-circle-labels'];
      expect(order).toEqual([...images, ...circles, 'ownship-symbol']);
    }, MAP_WAIT_TIMEOUT);
  await view.rerender({ instruments: instrumentsFixture({ gps: gpsFixture() }) });
  await expectImages([]);

  let rain = { ...OLD, tiles: BLOCKS };
  mapState.weatherImages = { satellite: null, rain };
  await expectImages([`rain-${OLD.unixMilliseconds}-2`]);
  let satellite = { ...OLD, tiles: [TILES[0]] };
  mapState.weatherImages = { satellite, rain };
  let satelliteLayer = `satellite-${OLD.unixMilliseconds}-7-66-43`;
  await expectImages([satelliteLayer, `rain-${OLD.unixMilliseconds}-2`]);
  mapState.weatherImages = { satellite, rain: { ...NEW, tiles: BLOCKS } };
  await expectImages([satelliteLayer, `rain-${NEW.unixMilliseconds}-2`]);
});
