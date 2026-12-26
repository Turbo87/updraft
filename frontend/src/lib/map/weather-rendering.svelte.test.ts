import type { Map as MapLibreMap } from 'maplibre-gl';
import type { WeatherTile } from '#lib/client/index.js';

import { afterEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';

import { MapState } from '#lib/map-state.svelte.js';
import { MAP_WAIT_TIMEOUT, mapProps } from './map.fixture';
import MapComponent from './Map.svelte';

/** The two tiles at the position of the ownship and west of it. */
const TILES: WeatherTile[] = [
  { zoom: 7, x: 66, y: 43, bounds: [5.625, 48.922, 8.4375, 50.736] },
  { zoom: 7, x: 65, y: 43, bounds: [2.8125, 48.922, 5.625, 50.736] },
];
const OLD = { unixMilliseconds: 600_000, tiles: TILES };
const NEW = { unixMilliseconds: 1_200_000, tiles: TILES };

afterEach(() => vi.restoreAllMocks());

async function solidTile(color: string): Promise<Response> {
  let canvas = new OffscreenCanvas(8, 8);
  let context = canvas.getContext('2d')!;
  context.fillStyle = color;
  context.fillRect(0, 0, 8, 8);
  return new Response(await canvas.convertToBlob());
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
  let around: WeatherTile = { zoom: 5, x: 16, y: 10, bounds: [0, 48.922, 11.25, 55.777] };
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
