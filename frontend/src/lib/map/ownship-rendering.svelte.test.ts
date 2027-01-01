import type { Map as MapLibreMap } from 'maplibre-gl';

import { flushSync } from 'svelte';
import { Point } from 'maplibre-gl';
import { afterEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';

import { instrumentsFixture } from '#lib/instruments.fixture.js';
import { MapState } from '#lib/map-state.svelte.js';
import { settingsFixture } from '#lib/settings.fixture.js';
import { deadReckon, groundMotion } from './dead-reckoning';
import { realDelay, useFakeFrames } from './frames.fixture';
import { MAP_WAIT_TIMEOUT, mapProps } from './map.fixture';
import MapComponent from './Map.svelte';
import { positionCoordinates } from './ownship';
import { OwnshipLayer } from './ownship-layer';

/** At zoom 14, this ownship moves about 5 pixels in each 16-millisecond frame. */
const MOVING_GPS = {
  position: { latitudeDegrees: 50.824, longitudeDegrees: 6.187 },
  altitudeMeters: 410,
  groundSpeedMetersPerSecond: 1000,
  trackDegrees: 90,
  turnRateDegreesPerSecond: null,
  fixTime: null,
  stale: false,
};

const RESTING_GPS = { ...MOVING_GPS, groundSpeedMetersPerSecond: null };

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

/** Returns the RGBA values of the rendered frame. WebGL returns the bottom row first. */
function readPixels(map: MapLibreMap): Uint8Array {
  let { width, height } = map.getCanvas();
  let gl = map.getCanvas().getContext('webgl2')!;
  let pixels = new Uint8Array(width * height * 4);
  gl.readPixels(0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
  return pixels;
}

/**
 * Returns the wingspan of the ownship symbol with its outline in the rendered frame in CSS pixels.
 *
 * The ownship must fly east or west, so that the wings cover the pixel rows. Rows
 * with only faint pixels are the soft edge of the outline, and do not count.
 */
function ownshipPixelWingspan(map: MapLibreMap): number {
  let { width, height, clientWidth } = map.getCanvas();
  let pixels = readPixels(map);
  let rows = new Set<number>();
  for (let index = 0; index < width * height; index++) {
    let alpha = pixels[index * 4 + 3];
    if (alpha >= 128) rows.add(Math.floor(index / width));
  }
  return rows.size * (clientWidth / width);
}

/**
 * Returns the center of the ownship symbol in the rendered frame in CSS pixels, or `null` without
 * a symbol.
 *
 * The test map draws nothing else.
 */
function ownshipPixelCenter(map: MapLibreMap): Point | null {
  return pixelCenter(map, map.getCanvas().clientHeight);
}

/**
 * Returns the center of the drawn pixels in the top `rows` of the rendered frame in CSS pixels, or
 * `null` without a drawn pixel.
 *
 * The green channel is high in the fill of the ownship symbol and low in its outline. As a weight,
 * it gives the center with a precision of less than a pixel.
 */
function pixelCenter(map: MapLibreMap, rows: number): Point | null {
  let { width, height, clientWidth } = map.getCanvas();
  let pixels = readPixels(map);
  // WebGL returns the bottom row first.
  let start = width * (height - Math.round(rows * (width / clientWidth)));

  let sum = new Point(0, 0);
  let total = 0;
  for (let index = start; index < width * height; index++) {
    let green = pixels[index * 4 + 1];
    if (green === 0) continue;
    let pixel = new Point((index % width) + 0.5, height - Math.floor(index / width) - 0.5);
    sum._add(pixel._mult(green));
    total += green;
  }
  return total === 0 ? null : sum.div(total).mult(clientWidth / width);
}

function reckonedCoordinates(seconds: number): [number, number] {
  let motion = groundMotion(MOVING_GPS);
  if (!motion) throw new Error('The moving fixture has no ground motion');
  return positionCoordinates(deadReckon(MOVING_GPS.position, motion, seconds).position);
}

/** Expects no layer above the ownship, except the empty layer for the labels of the task editor. */
function expectOwnshipOnTop(map: MapLibreMap) {
  expect(map.getLayersOrder().slice(-2)).toEqual(['ownship-symbol', 'task-label-anchor']);
}

/** Renders an ownship at rest, and returns the offset from its position to the center of its pixels. */
async function renderRestingOwnship() {
  let mapState = new MapState();
  mapState.zoom = 14;
  let instruments = instrumentsFixture({ gps: RESTING_GPS });
  // The pixels of the distance circles would count as pixels of the symbol.
  let settings = settingsFixture({ distanceCircles: false });
  let view = await render(MapComponent, { ...mapProps(mapState), instruments, settings });
  await vi.waitFor(() => expect(mapState.map?.loaded()).toBe(true), MAP_WAIT_TIMEOUT);
  let map = mapState.map!;

  let pixelOffset = new Point(0, 0);
  function measure() {
    let center = ownshipPixelCenter(map);
    if (center) pixelOffset = center.sub(map.project(positionCoordinates(RESTING_GPS.position)));
  }
  map.on('render', measure);
  await vi.waitFor(() => {
    map.triggerRepaint();
    expect(pixelOffset.mag()).toBeGreaterThan(0);
  }, MAP_WAIT_TIMEOUT);
  await map.once('idle');
  map.off('render', measure);
  return { map, mapState, view, pixelOffset };
}

/**
 * Moves the ownship for the time of `frames` display frames, and returns two values for each rendered
 * frame. `distances` has the distance in pixels between the drawn symbol and the position of the
 * ownship at its last movement. `ages` has the time since this movement in milliseconds.
 */
async function measureDistances(
  { map, view, pixelOffset }: Awaited<ReturnType<typeof renderRestingOwnship>>,
  frames: number,
  onStart?: () => void,
) {
  await useFakeFrames();
  let start = performance.now();
  let movedAt = start;
  let move = OwnshipLayer.prototype.move;
  vi.spyOn(OwnshipLayer.prototype, 'move').mockImplementation(function (
    this: OwnshipLayer,
    ...args
  ) {
    movedAt = performance.now();
    move.apply(this, args);
  });
  let distances: number[] = [];
  let ages: number[] = [];
  map.on('render', () => {
    let expected = map.project(reckonedCoordinates((movedAt - start) / 1000)).add(pixelOffset);
    ages.push(performance.now() - movedAt);
    distances.push(ownshipPixelCenter(map)?.dist(expected) ?? Infinity);
  });

  await view.rerender({ instruments: instrumentsFixture({ gps: MOVING_GPS }) });
  onStart?.();
  await vi.advanceTimersByTimeAsync(frames * 16);
  return { distances, ages };
}

it('draws the ownship in the same frame as the camera while the map follows it', async () => {
  let ownship = await renderRestingOwnship();

  let { distances, ages } = await measureDistances(ownship, 40);

  // The second frame is one display frame late, because the camera animation starts. After that, the
  // map renders each second display frame.
  expect(distances).toHaveLength(19);
  expect(Math.max(...distances)).toBeLessThan(0.5);
  // A changing age would make the movement uneven.
  expect(new Set(ages)).toEqual(new Set([0]));
});

it('draws the ownship in the same frame as the camera while the map returns to it', async () => {
  let ownship = await renderRestingOwnship();

  let { distances } = await measureDistances(ownship, 25, () => {
    ownship.mapState.followMode = false;
    flushSync();
    ownship.map.panBy([60, 40], { animate: false });
    ownship.mapState.followMode = true;
  });

  // The map renders each display frame during the ease, and each second one after it.
  expect(distances).toHaveLength(22);
  expect(Math.max(...distances)).toBeLessThan(0.5);
});

/** Moves the ownship. The returned `countFrames()` counts the rendered frames in a time in milliseconds. */
async function renderMovingOwnship() {
  let { map, mapState, view } = await renderRestingOwnship();
  await useFakeFrames();
  let frames = 0;
  map.on('render', () => frames++);
  // Each call starts dead reckoning again, which stops after 1.5 seconds.
  async function countFrames(milliseconds: number) {
    let { position } = MOVING_GPS;
    let latitudeDegrees = position.latitudeDegrees + performance.now() * 1e-9;
    let gps = { ...MOVING_GPS, position: { ...position, latitudeDegrees } };
    await view.rerender({ instruments: instrumentsFixture({ gps }) });
    frames = 0;
    await vi.advanceTimersByTimeAsync(milliseconds);
    return frames;
  }
  await countFrames(160);
  return { map, mapState, countFrames };
}

// The display has a fake frame every 16 milliseconds, so the limit uses each second one.
it('renders 30 frames per second while only the ownship moves', async () => {
  let { countFrames } = await renderMovingOwnship();

  expect(await countFrames(960)).toBe(30);
});

it('renders 30 frames per second while the map does not follow the ownship', async () => {
  let { mapState, countFrames } = await renderMovingOwnship();
  mapState.followMode = false;

  expect(await countFrames(960)).toBe(30);
});

it('renders each display frame during an animation', async () => {
  let { map, countFrames } = await renderMovingOwnship();
  map.zoomTo(13, { duration: 2000 });

  expect(await countFrames(960)).toBe(60);
});

it.each(['pointerdown', 'pointermove', 'pointerup', 'wheel'])(
  'renders each display frame for one second after a %s event',
  async (type) => {
    let { map, countFrames } = await renderMovingOwnship();
    map.getCanvas().dispatchEvent(new Event(type, { bubbles: true }));

    expect(await countFrames(960)).toBe(60);
    await countFrames(160);
    expect(await countFrames(960)).toBe(30);
  },
);

it('moves raster layers smoothly while the map follows the ownship', async () => {
  let { map, view } = await renderRestingOwnship();
  await useFakeFrames();
  // This ownship moves about 0.4 pixels in each frame of the map.
  let gps = { ...MOVING_GPS, groundSpeedMetersPerSecond: 40 };
  // `rerender()` sets the map style again, which removes layers from outside the style.
  await view.rerender({ instruments: instrumentsFixture({ gps }) });

  let canvas = document.createElement('canvas');
  canvas.width = canvas.height = 32;
  let context = canvas.getContext('2d')!;
  context.fillStyle = 'white';
  // The transparent edge makes the borders of the square soft, so that they show parts of a pixel.
  context.fillRect(8, 8, 16, 16);
  // The image is north of the ownship, so that its pixels are not in the rows of the symbol.
  let imageCenter = map.unproject([200, 50]);
  let corner = (x: number, y: number) => map.unproject([x, y]).toArray();
  map.addSource('image', {
    type: 'image',
    url: canvas.toDataURL(),
    coordinates: [corner(184, 34), corner(216, 34), corner(216, 66), corner(184, 66)],
  });
  let paint = { 'raster-fade-duration': 0 };
  map.addLayer({ id: 'image', type: 'raster', source: 'image', paint });
  // `vi.waitFor()` would advance the fake time.
  while (!map.getSource('image')!.loaded()) await realDelay();
  await vi.advanceTimersByTimeAsync(5 * 16);

  let offsets: number[] = [];
  map.on('render', () => {
    let x = pixelCenter(map, 100)?.x ?? Infinity;
    offsets.push(x - map.project(imageCenter).x);
  });
  await vi.advanceTimersByTimeAsync(40 * 16);

  expect(offsets).toHaveLength(20);
  expect(Math.max(...offsets) - Math.min(...offsets)).toBeLessThan(0.1);
});

it('lets the map become idle once when the ownship moves from the start', async () => {
  await useFakeFrames();
  let mapState = new MapState();
  let instruments = instrumentsFixture({ gps: MOVING_GPS });
  await render(MapComponent, { ...mapProps(mapState), instruments });
  let map = mapState.map!;
  let idle = false;
  void map.once('idle', () => (idle = true));

  // The map loads in real time. The fake time stays below the limit of dead reckoning, because the
  // map also becomes idle when the ownship stops.
  for (let frame = 0; frame < 85 && !idle; frame++) {
    await vi.advanceTimersByTimeAsync(16);
    await realDelay(50);
  }
  expect(idle).toBe(true);

  await vi.advanceTimersByTimeAsync(2 * 16);
  expect(map.isMoving()).toBe(true);
});

it('follows the ownship while a pressed mouse trembles', async () => {
  let { map, view, pixelOffset } = await renderRestingOwnship();
  await useFakeFrames();
  await view.rerender({ instruments: instrumentsFixture({ gps: MOVING_GPS }) });
  await vi.advanceTimersByTimeAsync(5 * 16);
  let distances: number[] = [];
  map.on('render', () => {
    let expected = map.project(map.getCenter()).add(pixelOffset);
    distances.push(ownshipPixelCenter(map)?.dist(expected) ?? Infinity);
  });

  let canvas = map.getCanvas();
  let { left, top } = canvas.getBoundingClientRect();
  let mouse = { clientX: left + 50, clientY: top + 50, buttons: 1, bubbles: true };
  canvas.dispatchEvent(new MouseEvent('mousedown', mouse));
  for (let frame = 0; frame < 20; frame++) {
    // A shorter movement than 3 pixels is not a drag for MapLibre.
    let clientX = mouse.clientX + (frame % 2);
    canvas.dispatchEvent(new MouseEvent('mousemove', { ...mouse, clientX }));
    await vi.advanceTimersByTimeAsync(16);
  }
  canvas.dispatchEvent(new MouseEvent('mouseup', { ...mouse, buttons: 0 }));

  // The press cancels the camera step of one frame.
  expect(Math.max(...distances.slice(1))).toBeLessThan(0.5);
});

it('keeps the ownship at the map center when each display frame brings a new position', async () => {
  let { map, view, pixelOffset } = await renderRestingOwnship();
  await useFakeFrames();
  let distances: number[] = [];
  map.on('render', () => {
    let expected = map.project(map.getCenter()).add(pixelOffset);
    distances.push(ownshipPixelCenter(map)?.dist(expected) ?? Infinity);
  });

  let position = { ...RESTING_GPS.position };
  for (let step = 0; step < 20; step++) {
    position.longitudeDegrees += 0.0005;
    let gps = { ...RESTING_GPS, position: { ...position } };
    await view.rerender({ instruments: instrumentsFixture({ gps }) });
    await vi.advanceTimersByTimeAsync(16);
  }

  expect(distances.length).toBeGreaterThanOrEqual(9);
  expect(Math.max(...distances)).toBeLessThan(0.5);
});

it.each([
  ['near', { latitudeDegrees: 50.9, longitudeDegrees: 6.2 }],
  ['far', { latitudeDegrees: 37.422, longitudeDegrees: -122.084 }],
])('draws the ownship of another mode after a %s jump', async (_, previous) => {
  let { map, view, pixelOffset } = await renderRestingOwnship();
  await view.rerender({
    instruments: instrumentsFixture({ gps: { ...RESTING_GPS, position: previous } }),
  });
  await vi.waitFor(
    () => expect(map.getCenter().lng).toBeCloseTo(previous.longitudeDegrees, 6),
    MAP_WAIT_TIMEOUT,
  );

  await view.rerender({ modeNumber: 2, instruments: instrumentsFixture() });
  let drawn: Point | null = null;
  map.on('render', () => (drawn = ownshipPixelCenter(map)));
  await view.rerender({ instruments: instrumentsFixture({ gps: RESTING_GPS }) });

  await vi.waitFor(() => {
    let expected = map.project(positionCoordinates(RESTING_GPS.position)).add(pixelOffset);
    expect(drawn?.dist(expected)).toBeLessThan(0.5);
  }, MAP_WAIT_TIMEOUT);
  expectOwnshipOnTop(map);
});

it('draws the ownship at the same size at each zoom level', async () => {
  let { map } = await renderRestingOwnship();
  let wingspan = 0;
  map.on('render', () => (wingspan = ownshipPixelWingspan(map)));

  for (let zoom of [6, 10, 14]) {
    let rendered = map.once('idle');
    map.jumpTo({ zoom });
    map.triggerRepaint();
    await rendered;
    // The wings are 52.4 pixels wide, and the outline adds 1.5 pixels at each wing tip.
    expect(Math.abs(wingspan - 55.4)).toBeLessThan(1.5);
  }
});

it('draws the ownship above the traffic', async () => {
  let { map } = await renderRestingOwnship();

  expectOwnshipOnTop(map);
});

it('draws the ownship again after the loss of the WebGL context', async () => {
  let { map, pixelOffset } = await renderRestingOwnship();
  let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
  let context = map.getCanvas().getContext('webgl2')!.getExtension('WEBGL_lose_context')!;

  let lost = map.once('webglcontextlost');
  context.loseContext();
  await lost;
  expect(map.getLayer('ownship-symbol')).toBeUndefined();
  let lostLayers = ['distance-circles-line', 'distance-circle-labels', 'ownship-symbol'];
  expect(warn.mock.calls).toEqual(
    lostLayers.map((id) => [
      expect.stringContaining(`Custom layer with id '${id}' cannot be restored`),
    ]),
  );

  let drawn: Point | null = null;
  map.on('render', () => {
    drawn = ownshipPixelCenter(map);
  });
  // The browser ignores a restore before all listeners of the loss have run.
  await new Promise((resolve) => setTimeout(resolve));
  context.restoreContext();
  await vi.waitFor(() => expect(drawn).not.toBeNull(), MAP_WAIT_TIMEOUT);
  let expected = map.project(positionCoordinates(RESTING_GPS.position)).add(pixelOffset);
  expect(drawn!.dist(expected)).toBeLessThan(0.5);
  expectOwnshipOnTop(map);
});
