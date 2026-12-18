import type * as GeoJSON from 'geojson';
import type { ErrorEvent, GeoJSONSourceDiff } from 'maplibre-gl';

import { afterEach, beforeEach, expect, it, vi } from 'vitest';

import { SourceUpdates } from './source-updates';

let frames: (() => void)[] = [];

beforeEach(() => {
  frames = [];
  vi.stubGlobal('requestAnimationFrame', (callback: () => void) => frames.push(callback));
  vi.stubGlobal('cancelAnimationFrame', (handle: number) => {
    frames[handle - 1] = () => {};
  });
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

/** Runs the requested frames and the promise callbacks that follow them. */
async function runFrame() {
  for (let callback of frames.splice(0)) callback();
  await new Promise((resolve) => setTimeout(resolve));
}

function feature(id: number, name = 'first'): GeoJSON.Feature {
  return {
    type: 'Feature',
    id,
    geometry: { type: 'Point', coordinates: [6, 50] },
    properties: { name },
  };
}

function collection(...features: GeoJSON.Feature[]): GeoJSON.FeatureCollection {
  return { type: 'FeatureCollection', features };
}

function setup() {
  let listeners = new Set<(event: ErrorEvent) => void>();
  let source = {
    setData: vi.fn<(data: GeoJSON.GeoJSON | string) => Promise<void>>(async () => {}),
    updateData: vi.fn<(diff: GeoJSONSourceDiff) => Promise<void>>(async () => {}),
    on: (_type: 'error', listener: (event: ErrorEvent) => void) => {
      listeners.add(listener);
      return { unsubscribe: () => listeners.delete(listener) };
    },
  };
  let error = new Error('worker update failed');
  /** Fails like MapLibre, which resolves the promise of a failed update. */
  async function fail() {
    for (let listener of listeners) listener({ type: 'error', error });
  }
  let currentData = vi.fn(() => collection(feature(1)));
  let updates = new SourceUpdates(source, 'Test', currentData);
  return { source, error, fail, currentData, updates };
}

it('sends the diffs of one frame as one update', async () => {
  let { source, updates } = setup();

  updates.update({ add: [feature(1), feature(2)] });
  updates.update({ remove: [0, 1] });
  updates.update({ add: [feature(2, 'second'), feature(3)] });
  expect(source.updateData).not.toHaveBeenCalled();
  await runFrame();

  expect(source.updateData).toHaveBeenCalledExactlyOnceWith({
    remove: [0, 1],
    add: [feature(2, 'second'), feature(3)],
  });
});

it('adds a feature again after its removal', async () => {
  let { source, updates } = setup();

  updates.update({ remove: [1] });
  updates.update({ add: [feature(1)] });
  await runFrame();

  expect(source.updateData).toHaveBeenCalledExactlyOnceWith({ remove: [1], add: [feature(1)] });
});

it('discards the earlier diffs of a frame on `removeAll`', async () => {
  let { source, updates } = setup();

  updates.update({ remove: [0], add: [feature(1)] });
  updates.update({ removeAll: true, add: [feature(2)] });
  updates.update({ add: [feature(3)] });
  await runFrame();

  expect(source.updateData).toHaveBeenCalledExactlyOnceWith({
    removeAll: true,
    add: [feature(2), feature(3)],
  });
});

it('merges the diffs that arrive during an update into the next update', async () => {
  let { source, updates } = setup();
  let complete = () => {};
  source.updateData.mockReturnValueOnce(new Promise((resolve) => (complete = resolve)));

  updates.update({ add: [feature(1)] });
  await runFrame();
  updates.update({ add: [feature(2)] });
  await runFrame();
  updates.update({ add: [feature(3)] });
  await runFrame();
  expect(source.updateData).toHaveBeenCalledOnce();

  complete();
  await runFrame();
  expect(source.updateData).toHaveBeenCalledOnce();
  await runFrame();

  expect(source.updateData).toHaveBeenCalledTimes(2);
  expect(source.updateData).toHaveBeenLastCalledWith({ add: [feature(2), feature(3)] });
});

it('rebuilds with the data of the frame and discards the waiting diffs', async () => {
  let { source, currentData, updates } = setup();

  updates.update({ add: [feature(1)] });
  updates.rebuild();
  updates.update({ add: [feature(2)] });
  currentData.mockReturnValue(collection(feature(1), feature(2)));
  await runFrame();
  await runFrame();

  expect(source.setData).toHaveBeenCalledExactlyOnceWith(collection(feature(1), feature(2)));
  expect(source.updateData).not.toHaveBeenCalled();
});

it('warns and rebuilds the source after a failed update', async () => {
  let { source, error, fail, updates } = setup();
  source.updateData.mockImplementationOnce(fail);
  let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});

  updates.update({ add: [feature(1)] });
  await runFrame();
  await runFrame();

  let message = 'Test source update failed. Rebuilding the source.';
  expect(warn).toHaveBeenCalledExactlyOnceWith(message, error);
  expect(source.setData).toHaveBeenCalledExactlyOnceWith(collection(feature(1)));
});

it('rebuilds the source with the next change after a failed rebuild', async () => {
  let { source, error, fail, updates } = setup();
  source.setData.mockImplementationOnce(fail);
  let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});

  updates.rebuild();
  await runFrame();
  await runFrame();
  expect(warn).toHaveBeenCalledExactlyOnceWith('Test source rebuild failed.', error);
  expect(source.setData).toHaveBeenCalledOnce();

  updates.update({ add: [feature(1)] });
  await runFrame();

  expect(source.setData).toHaveBeenCalledTimes(2);
  expect(source.updateData).not.toHaveBeenCalled();
});

it('sends nothing after a stop', async () => {
  let { source, updates } = setup();
  let complete = () => {};
  source.updateData.mockReturnValueOnce(new Promise((resolve) => (complete = resolve)));

  updates.update({ add: [feature(1)] });
  await runFrame();
  updates.update({ add: [feature(2)] });
  updates.stop();
  complete();
  await runFrame();
  await runFrame();
  expect(source.updateData).toHaveBeenCalledOnce();
});

it('cancels the requested frame on a stop', async () => {
  let { source, updates } = setup();

  updates.update({ add: [feature(1)] });
  updates.stop();
  await runFrame();

  expect(source.updateData).not.toHaveBeenCalled();
});
