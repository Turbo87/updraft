import type { Map as MapLibreMap } from 'maplibre-gl';

import { Point } from 'maplibre-gl';
import { afterEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';

import { instrumentsFixture } from '#lib/instruments.fixture.js';
import { MapState } from '#lib/map-state.svelte.js';
import { useFakeFrames } from './frames.fixture';
import { drawnDistanceCircles, MAP_WAIT_TIMEOUT, mapProps } from './map.fixture';
import MapComponent from './Map.svelte';
import { pixelsPerMeter } from './trail';

/**
 * At zoom 11, the circle of 2 km has a radius of 83 pixels. The ownship flies east, because the
 * circles change their size with the latitude.
 */
const RESTING_GPS = {
  position: { latitudeDegrees: 50.824, longitudeDegrees: 6.187 },
  altitudeMeters: 410,
  groundSpeedMetersPerSecond: null,
  trackDegrees: 90,
  turnRateDegreesPerSecond: null,
  fixTime: null,
  stale: false,
};

const RADIUS = 2000 * pixelsPerMeter(RESTING_GPS.position.latitudeDegrees, 11);

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

async function renderCircles(gps = RESTING_GPS) {
  let mapState = new MapState();
  let instruments = instrumentsFixture({ gps });
  let view = await render(MapComponent, { ...mapProps(mapState), instruments });
  await vi.waitFor(() => {
    expect(mapState.map?.loaded()).toBe(true);
    expect(drawnDistanceCircles(mapState.map!).labels).not.toHaveLength(0);
  }, MAP_WAIT_TIMEOUT);
  return { map: mapState.map!, mapState, view };
}

/** Returns the RGBA values of the next frame of the map, from the bottom row to the top row. */
function framePixels(map: MapLibreMap): Uint8Array {
  let { width, height } = map.getCanvas();
  let gl = map.getCanvas().getContext('webgl2')!;
  let pixels = new Uint8Array(width * height * 4);
  map.once('render', () => {
    gl.readPixels(0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
  });
  map.redraw();
  return pixels;
}

/** Returns the opacity of a pixel, from 0 to 255. The test map has no background. */
function opacity(map: MapLibreMap, pixels: Uint8Array, { x, y }: { x: number; y: number }) {
  let { width, height, clientWidth } = map.getCanvas();
  let ratio = width / clientWidth;
  let row = height - 1 - Math.floor(y * ratio);
  return pixels[(row * width + Math.floor(x * ratio)) * 4 + 3];
}

/** Moves the ownship by about 5 pixels in each display frame, and returns the pixels of each map frame. */
async function moveOwnship(
  { map, view }: Awaited<ReturnType<typeof renderCircles>>,
  gps: Partial<{ groundSpeedMetersPerSecond: number }> = {},
) {
  await useFakeFrames();
  let { width, height } = map.getCanvas();
  let gl = map.getCanvas().getContext('webgl2')!;
  let frames: Uint8Array[] = [];
  map.on('render', () => {
    let pixels = new Uint8Array(width * height * 4);
    gl.readPixels(0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
    frames.push(pixels);
  });
  let position = { ...RESTING_GPS.position };
  for (let step = 0; step < 20; step++) {
    position.longitudeDegrees += 0.0017;
    let instruments = instrumentsFixture({
      gps: { ...RESTING_GPS, ...gps, position: { ...position } },
    });
    await view.rerender({ instruments });
    await vi.advanceTimersByTimeAsync(16);
  }
  return frames;
}

/** Returns the largest difference between the same color channel of two frames, from 0 to 255. */
function largestDifference(a: Uint8Array, b: Uint8Array) {
  return a.reduce((largest, value, index) => Math.max(largest, Math.abs(value - b[index])), 0);
}

it.each([
  ['received positions', {}],
  ['dead reckoning', { groundSpeedMetersPerSecond: 1000 }],
])('stay in place on the screen while the map follows %s', async (_, gps) => {
  let circles = await renderCircles();
  let before = framePixels(circles.map);

  let frames = await moveOwnship(circles, gps);

  expect(frames.length).toBeGreaterThanOrEqual(9);
  // The ownship, the lines, and the labels cover the same pixels in each frame.
  for (let frame of frames) expect(largestDifference(before, frame)).toBeLessThan(10);
});

it('stay at the ownship while the pilot pans the map', async () => {
  let { map, mapState } = await renderCircles();
  let [before] = drawnDistanceCircles(map).labels;
  mapState.followMode = false;

  map.panBy([12, -9], { animate: false });
  framePixels(map);

  let [after] = drawnDistanceCircles(map).labels;
  expect(after.x).toBeCloseTo(before.x - 12, 3);
  expect(after.y).toBeCloseTo(before.y + 9, 3);
});

it('let the map rest while the ownship does not move', async () => {
  let { map } = await renderCircles();
  await useFakeFrames();
  map.triggerRepaint();
  // The `FrameLimiter` can hold back a request until after an `idle` event of the map.
  await vi.advanceTimersByTimeAsync(200);
  let rendered = vi.fn();
  map.on('render', rendered);

  await vi.advanceTimersByTimeAsync(1000);

  expect(rendered).not.toHaveBeenCalled();
});

it.each([
  [0, 0],
  [130, 0],
  [0, 50],
  [40, 60],
])('draw the lines and the labels with a bearing of %s° and a pitch of %s°', async (...camera) => {
  let [bearing, pitch] = camera;
  let { map } = await renderCircles();
  map.jumpTo({ bearing, pitch });
  let pixels = framePixels(map);

  let [label] = drawnDistanceCircles(map).labels;
  expect(label.text).toBe('2 km');
  expect(opacity(map, pixels, label)).toBeGreaterThan(200);
  expect(label.x).toBeCloseTo(map.getCanvas().clientWidth / 2, 0);
  if (pitch === 0) expect(label.scale).toBeCloseTo(1, 6);
  else expect(label.scale).toBeLessThan(1);

  // The circle also passes the points that are 2 km in the east and in the west of the ownship.
  let center = map.project(map.getCenter());
  let east = map.project([
    RESTING_GPS.position.longitudeDegrees + (RADIUS / (512 * 2 ** 11)) * 360,
    RESTING_GPS.position.latitudeDegrees,
  ]);
  let inside = center.add(east.sub(center).mult(0.8));
  expect(opacity(map, pixels, east)).toBeGreaterThan(80);
  expect(opacity(map, pixels, inside)).toBe(0);
});

it('draw in the copy of the world that the map shows', async () => {
  let position = { ...RESTING_GPS.position, longitudeDegrees: 179.999 };
  let { map, mapState } = await renderCircles({ ...RESTING_GPS, position });
  mapState.followMode = false;
  map.jumpTo({ center: [-179.999, position.latitudeDegrees] });

  let pixels = framePixels(map);

  let [label] = drawnDistanceCircles(map).labels;
  let ownship = map.project([-180.001, position.latitudeDegrees]);
  expect(new Point(label.x, label.y).dist(ownship.sub(new Point(0, RADIUS)))).toBeLessThan(0.5);
  expect(opacity(map, pixels, label)).toBeGreaterThan(200);
});

it('draw again after the loss of the WebGL context', async () => {
  let { map } = await renderCircles();
  let { labels } = drawnDistanceCircles(map);
  vi.spyOn(console, 'warn').mockImplementation(() => {});
  let context = map.getCanvas().getContext('webgl2')!.getExtension('WEBGL_lose_context')!;

  let lost = map.once('webglcontextlost');
  context.loseContext();
  await lost;
  expect(map.getLayer('distance-circles-line')).toBeUndefined();
  // The browser ignores a restore before all listeners of the loss have run.
  await new Promise((resolve) => setTimeout(resolve));
  context.restoreContext();

  await vi.waitFor(
    () => expect(drawnDistanceCircles(map).labels).toEqual(labels),
    MAP_WAIT_TIMEOUT,
  );
  expect(opacity(map, framePixels(map), labels[0])).toBeGreaterThan(200);
});

it('show their labels in another font when their font does not load', async () => {
  let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
  vi.spyOn(document.fonts, 'load').mockRejectedValue(new Error('no network'));

  await renderCircles();

  expect(warn).toHaveBeenCalledExactlyOnceWith(
    'Font for the distance circles did not load: Error: no network',
  );
});
