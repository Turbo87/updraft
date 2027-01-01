import { mockConvertFileSrc } from '@tauri-apps/api/mocks';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { taskValuesFixture } from '#lib/task/task.fixture.js';
import { TauriClient } from './tauri';

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  channels: [] as { onmessage: (value: unknown) => void }[],
}));
vi.mock('@tauri-apps/api/core', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@tauri-apps/api/core')>()),
  invoke: mocks.invoke,
  Channel: class {
    id = mocks.channels.length;
    onmessage: (value: unknown) => void = () => {};
    constructor() {
      mocks.channels.push(this);
    }
  },
}));

beforeEach(() => {
  vi.stubGlobal('window', {});
  mockConvertFileSrc('macos');
  mocks.invoke.mockReset();
  mocks.channels.length = 0;
});

afterEach(() => vi.unstubAllGlobals());

it('forwards a typed settings change', async () => {
  let change = { type: 'locale' as const, locale: 'de' as const };
  mocks.invoke.mockResolvedValue(undefined);
  await new TauriClient().changeSetting(change);
  expect(mocks.invoke).toHaveBeenCalledExactlyOnceWith('change_setting', { change, mode: null });
});

it('inspects a position and returns the inspection', async () => {
  let inspection = { terrainElevationMeters: 642, glide: null };
  mocks.invoke.mockResolvedValue(inspection);
  let position = { latitudeDegrees: 50.5, longitudeDegrees: 6.25 };
  expect(await new TauriClient().inspectPosition(position)).toEqual(inspection);
  expect(mocks.invoke).toHaveBeenCalledExactlyOnceWith('inspect_position', {
    ...position,
    mode: null,
  });
});

it('asks for the values of a moved target', async () => {
  let preview = { taskValues: taskValuesFixture(), navigation: null };
  mocks.invoke.mockResolvedValue(preview);
  let position = { latitudeDegrees: 50.5, longitudeDegrees: 6.25 };
  expect(await new TauriClient().previewTarget('task', 1, position)).toEqual(preview);
  expect(mocks.invoke).toHaveBeenCalledExactlyOnceWith('preview_target', {
    taskId: 'task',
    id: 1,
    position,
    mode: null,
  });
});

it('loads a glider, a flight track, and a profile picture from WeGlide', async () => {
  let client = new TauriClient();
  let glider = { flight: null, pilot: { name: 'Jane Doe', picture: 'u/Example.jpg' } };
  let track = { serverUnixMilliseconds: 0, parts: [] };
  let stored = { ageMilliseconds: 1000, track };
  for (let value of [glider, track, stored, 'data:image/jpeg;base64,']) {
    mocks.invoke.mockResolvedValueOnce(value);
  }
  let position = { latitudeDegrees: 50.5, longitudeDegrees: 6.25 };

  expect(await client.loadWeglideGlider('DD1234', position)).toEqual(glider);
  expect(await client.loadWeglideFlightTrack('DD1234')).toEqual(track);
  expect(await client.storedWeglideFlightTrack('DD1234')).toEqual(stored);
  expect(await client.loadWeglidePicture('u/Example.jpg')).toBe('data:image/jpeg;base64,');
  expect(mocks.invoke.mock.calls).toEqual([
    ['load_weglide_glider', { radioId: 'DD1234', ...position, mode: null }],
    ['load_weglide_flight_track', { radioId: 'DD1234', mode: null }],
    ['stored_weglide_flight_track', { radioId: 'DD1234', mode: null }],
    ['load_weglide_picture', { path: 'u/Example.jpg', mode: null }],
  ]);
});

it('finds the nearby features and returns them', async () => {
  let features = { airspaces: [], waypoints: [] };
  mocks.invoke.mockResolvedValue(features);
  let position = { latitudeDegrees: 50.5, longitudeDegrees: 6.25 };
  expect(await new TauriClient().nearbyFeatures(position, 800)).toEqual(features);
  expect(mocks.invoke).toHaveBeenCalledExactlyOnceWith('nearby_features', {
    ...position,
    waypointRadiusMeters: 800,
  });
});

it('measures an airspace distance and returns the result', async () => {
  let distance = { inside: false, distanceMeters: 3210 };
  mocks.invoke.mockResolvedValue(distance);
  let position = { latitudeDegrees: 50.5, longitudeDegrees: 6.25 };
  expect(await new TauriClient().airspaceDistance('1:0:2', position)).toEqual(distance);
  expect(mocks.invoke).toHaveBeenCalledExactlyOnceWith('airspace_distance', {
    id: '1:0:2',
    ...position,
  });
});

it.each([
  ['setAirspaceEnabled', 'set_airspace_enabled', { mode: null }],
  ['setWaypointsEnabled', 'set_waypoints_enabled', { mode: null }],
  ['setBasemapEnabled', 'set_basemap_enabled', {}],
  ['setTerrainEnabled', 'set_terrain_enabled', {}],
] as const)('forwards %s and propagates failures', async (method, command, mode) => {
  let client = new TauriClient();
  mocks.invoke.mockResolvedValueOnce(undefined).mockRejectedValueOnce(new Error('storage failed'));
  await client[method]('local.txt', false);
  await expect(client[method]('local.txt', true)).rejects.toThrow('storage failed');
  expect(mocks.invoke.mock.calls).toEqual([
    [command, { sourceName: 'local.txt', enabled: false, ...mode }],
    [command, { sourceName: 'local.txt', enabled: true, ...mode }],
  ]);
});

it.each(['macos', 'windows'] as const)('builds arrival URLs on %s', async (os) => {
  mockConvertFileSrc(os);
  let origin = os === 'windows' ? 'http://updraft.localhost' : 'updraft://localhost';
  let start = Promise.withResolvers<string>();
  mocks.invoke.mockReturnValueOnce(start.promise).mockResolvedValue(undefined);
  let update = vi.fn();
  let error = vi.fn();
  let bounds: [number, number, number, number] = [0, 0, 1, 1];
  let subscription = new TauriClient().subscribeArrivals(bounds, update, error);
  expect(mocks.invoke).toHaveBeenCalledWith('start_arrivals', {
    bounds,
    channel: mocks.channels[0],
    mode: null,
  });
  mocks.channels[0].onmessage({ type: 'ready', generation: 7, revision: 1 });
  mocks.channels[0].onmessage({ type: 'ready', generation: 7, revision: 2 });
  expect(update).not.toHaveBeenCalled();
  start.resolve('12');
  await subscription.updateViewport([1, 1, 2, 2]);
  expect(update).toHaveBeenCalledExactlyOnceWith({
    generation: 7,
    url: `${origin}/arrivals/12.geojson?v=2`,
  });
  expect(mocks.invoke).toHaveBeenLastCalledWith('update_arrival_viewport', {
    id: '12',
    bounds: [1, 1, 2, 2],
  });
  mocks.channels[0].onmessage({ type: 'ready', generation: 8, revision: 3 });
  expect(update).toHaveBeenLastCalledWith({
    generation: 8,
    url: `${origin}/arrivals/12.geojson?v=3`,
  });
  mocks.channels[0].onmessage({ type: 'failed' });
  expect(error).toHaveBeenCalledExactlyOnceWith(new Error('Arrival worker stopped'));
  await subscription.close();
  await subscription.close();
  expect(mocks.invoke.mock.calls.filter(([command]) => command === 'stop_arrivals')).toEqual([
    ['stop_arrivals', { id: '12' }],
  ]);
});

it('discards a buffered notification when the worker fails before startup completes', async () => {
  let start = Promise.withResolvers<string>();
  mocks.invoke.mockReturnValueOnce(start.promise).mockResolvedValue(undefined);
  let update = vi.fn();
  let error = vi.fn();
  let subscription = new TauriClient().subscribeArrivals([0, 0, 1, 1], update, error);
  mocks.channels[0].onmessage({ type: 'ready', generation: 1, revision: 1 });
  mocks.channels[0].onmessage({ type: 'failed' });
  start.resolve('3');
  await subscription.updateViewport([0, 0, 1, 1]);
  expect(update).not.toHaveBeenCalled();
  expect(error).toHaveBeenCalledExactlyOnceWith(new Error('Arrival worker stopped'));
  await subscription.close();
});

it('closes a subscription that finishes starting after unmount', async () => {
  let start = Promise.withResolvers<string>();
  mocks.invoke.mockReturnValueOnce(start.promise).mockResolvedValue(undefined);
  let update = vi.fn();
  let error = vi.fn();
  let subscription = new TauriClient().subscribeArrivals([0, 0, 1, 1], update, error);
  let movement = subscription.updateViewport([1, 1, 2, 2]);
  let closing = subscription.close();
  mocks.channels[0].onmessage({ type: 'ready', generation: 1, revision: 1 });
  start.resolve('3');
  await Promise.all([closing, movement]);
  expect(mocks.invoke.mock.calls.map(([command]) => command)).toEqual([
    'start_arrivals',
    'stop_arrivals',
  ]);
  expect(update).not.toHaveBeenCalled();
  expect(error).not.toHaveBeenCalled();
});

it('reports startup failures and propagates command failures', async () => {
  mocks.invoke.mockRejectedValueOnce(new Error('start failed'));
  let error = vi.fn();
  let failed = new TauriClient().subscribeArrivals([0, 0, 1, 1], vi.fn(), error);
  await failed.updateViewport([0, 0, 1, 1]);
  expect(error).toHaveBeenCalledExactlyOnceWith(new Error('start failed'));
  await failed.close();
  expect(mocks.invoke).toHaveBeenCalledTimes(1);
  mocks.invoke.mockResolvedValueOnce('4').mockRejectedValue(new Error('command failed'));
  let subscription = new TauriClient().subscribeArrivals([0, 0, 1, 1], vi.fn(), error);
  await expect(subscription.updateViewport([0, 0, 2, 2])).rejects.toThrow('command failed');
  await expect(subscription.close()).rejects.toThrow('command failed');
});

it('forwards data selection, import, and discard commands', async () => {
  let client = new TauriClient();
  let selected = { selectionId: '4', sourceName: 'local.cup', dataType: 'waypoints' };
  mocks.invoke
    .mockResolvedValueOnce(selected)
    .mockResolvedValueOnce(selected)
    .mockResolvedValueOnce(undefined);
  expect(await client.selectDataFile()).toEqual(selected);
  expect(await client.importDataFile('4')).toEqual(selected);
  await client.discardDataFile('4');
  expect(mocks.invoke.mock.calls).toEqual([
    ['select_data_file'],
    ['import_data_file', { selectionId: '4', mode: null }],
    ['discard_data_file', { selectionId: '4' }],
  ]);
  mocks.invoke.mockRejectedValue(new Error('read failed'));
  await expect(client.selectDataFile()).rejects.toThrow('read failed');
  await expect(client.importDataFile('4')).rejects.toThrow('read failed');
  await expect(client.discardDataFile('4')).rejects.toThrow('read failed');
});

describe.each([
  [
    'subscribeBasemaps',
    'subscribe_basemaps',
    'unsubscribe_basemaps',
    { generation: 0, sources: [{ sourceName: 'local.mbtiles', type: 'active' }] },
  ],
  [
    'subscribeTerrain',
    'subscribe_terrain',
    'unsubscribe_terrain',
    { generation: 0, sources: [{ sourceName: 'local.terrain', type: 'active' }] },
  ],
  [
    'subscribeEnrouteDownloads',
    'subscribe_enroute_downloads',
    'unsubscribe_enroute_downloads',
    [
      { path: 'Europe/Malta.mbtiles', type: 'downloading', downloaded: 12, total: 100 },
      { path: 'Europe/Germany.mbtiles', type: 'queued' },
      { path: 'Europe/France.mbtiles', type: 'failed' },
    ],
  ],
  [
    'subscribeEnrouteCatalog',
    'subscribe_enroute_catalog',
    'unsubscribe_enroute_catalog',
    { cached: null, refreshing: true, error: false },
  ],
  [
    'subscribeDebugRecordingStatus',
    'subscribe_debug_recording_status',
    'unsubscribe_debug_recording_status',
    { activeFile: '2026-12-09T14-03-27Z.pcapng.gz', lastError: null },
  ],
  [
    'subscribeOgnStatus',
    'subscribe_ogn_status',
    'unsubscribe_ogn_status',
    {
      state: { type: 'working' },
      lastSuccess: { unixMilliseconds: 1_797_626_740_000, reports: 3 },
    },
  ],
  [
    'subscribeIgcLogStatus',
    'subscribe_igc_log_status',
    'unsubscribe_igc_log_status',
    { openLog: { takeoff: 1_767_268_800_000 }, writeFailed: false },
  ],
] as const)('%s', (method, subscribe, unsubscribe, status) => {
  it('delivers status and closes native registration after pending startup', async () => {
    let start = Promise.withResolvers<void>();
    mocks.invoke.mockReturnValueOnce(start.promise).mockResolvedValue(undefined);
    let update = vi.fn();
    let error = vi.fn();
    let subscription = new TauriClient()[method](update, error);
    let channel = mocks.channels[0];
    channel.onmessage(status);
    expect(update).toHaveBeenCalledExactlyOnceWith(status);
    let closing = subscription.close();
    expect(subscription.close()).toBe(closing);
    channel.onmessage(status);
    expect(update).toHaveBeenCalledTimes(1);
    expect(mocks.invoke).toHaveBeenCalledTimes(1);
    start.resolve();
    await closing;
    expect(mocks.invoke.mock.calls).toEqual([
      [subscribe, { channel }],
      [unsubscribe, { channelId: 0 }],
    ]);
    expect(error).not.toHaveBeenCalled();
  });

  it.each([false, true])('handles startup failure with closed=%s', async (closed) => {
    let start = Promise.withResolvers<void>();
    mocks.invoke.mockReturnValueOnce(start.promise);
    let error = vi.fn();
    let update = vi.fn();
    let subscription = new TauriClient()[method](update, error);
    let closing = closed ? subscription.close() : undefined;
    let failure = new Error('subscription failed');
    start.reject(failure);
    await start.promise.catch(() => {});
    mocks.channels[0].onmessage(status);
    expect(update).not.toHaveBeenCalled();
    await (closing ?? subscription.close());
    expect(error.mock.calls).toEqual(closed ? [] : [[failure]]);
    expect(mocks.invoke).toHaveBeenCalledTimes(1);
  });

  it('propagates native unsubscribe failures', async () => {
    mocks.invoke
      .mockResolvedValueOnce(undefined)
      .mockRejectedValueOnce(new Error('unsubscribe failed'));
    let subscription = new TauriClient()[method](vi.fn(), vi.fn());
    await expect(subscription.close()).rejects.toThrow('unsubscribe failed');
  });
});

it('names the layer in all weather commands', async () => {
  let client = new TauriClient();
  mocks.invoke.mockResolvedValue(undefined);
  let update = vi.fn();
  let status = { image: null, pastImages: [], problem: 'offline' };

  let subscription = client.subscribeWeatherLayer('satellite', update, vi.fn());
  let channel = mocks.channels[0];
  channel.onmessage(status);
  await client.setWeatherViewport('satellite', { bounds: [1, 2, 3, 4], zoom: 5 });
  await client.selectWeatherImage('satellite', 1797681600000);
  await subscription.close();

  expect(update).toHaveBeenCalledExactlyOnceWith(status);
  expect(mocks.invoke.mock.calls).toEqual([
    ['subscribe_weather_layer', { layer: 'satellite', channel }],
    ['set_weather_viewport', { layer: 'satellite', viewport: { bounds: [1, 2, 3, 4], zoom: 5 } }],
    ['select_weather_image', { layer: 'satellite', unixMilliseconds: 1797681600000 }],
    ['unsubscribe_weather_layer', { layer: 'satellite', channelId: 0 }],
  ]);
});

it('sends the automatic locale without a mode', async () => {
  mocks.invoke.mockResolvedValue(undefined);
  await new TauriClient().setAutomaticLocale('de');
  expect(mocks.invoke).toHaveBeenCalledExactlyOnceWith('set_automatic_locale', { locale: 'de' });
});

it('sends the commands for the IGC logs', async () => {
  let client = new TauriClient();
  let name = '2026-01-01-XUP-K7M2QX-01.igc';
  let logs = [{ name, date: 1_767_225_600_000, flight: null, signed: false }];
  mocks.invoke.mockResolvedValue(undefined).mockResolvedValueOnce(logs);

  expect(await client.listIgcLogs()).toEqual(logs);
  await client.shareIgcLog(name);
  await client.stopIgcLog();

  expect(mocks.invoke.mock.calls).toEqual([
    ['list_igc_logs'],
    ['share_igc_log', { name }],
    ['stop_igc_log', { mode: null }],
  ]);
});

it('lists debug recordings and propagates failures', async () => {
  let client = new TauriClient();
  let recordings = [{ name: '2026-12-09T14-03-27Z.pcapng.gz', startedAt: 1796825007000, size: 3 }];
  mocks.invoke.mockResolvedValueOnce(recordings).mockRejectedValueOnce(new Error('list failed'));
  expect(await client.listDebugRecordings()).toEqual(recordings);
  await expect(client.listDebugRecordings()).rejects.toThrow('list failed');
  expect(mocks.invoke.mock.calls).toEqual([['list_debug_recordings'], ['list_debug_recordings']]);
});

it('lists log files and propagates failures', async () => {
  let client = new TauriClient();
  let files = [{ name: 'updraft.2026-12-26.log', date: 1_798_243_200_000, size: 3 }];
  mocks.invoke.mockResolvedValueOnce(files).mockRejectedValueOnce(new Error('list failed'));
  expect(await client.listLogFiles()).toEqual(files);
  await expect(client.listLogFiles()).rejects.toThrow('list failed');
  expect(mocks.invoke.mock.calls).toEqual([['list_log_files'], ['list_log_files']]);
});

it.each([
  ['deleteDebugRecording', 'delete_debug_recording'],
  ['shareDebugRecording', 'share_debug_recording'],
  ['replayDebugRecording', 'replay_debug_recording'],
  ['deleteIgcLog', 'delete_igc_log'],
  ['replayIgcLog', 'replay_igc_log'],
  ['shareLogFile', 'share_log_file'],
] as const)('forwards %s and propagates failures', async (method, command) => {
  let client = new TauriClient();
  let name = '2026-12-09T14-03-27Z.pcapng.gz';
  mocks.invoke.mockResolvedValueOnce(undefined).mockRejectedValueOnce(new Error('file failed'));
  await client[method](name);
  await expect(client[method](name)).rejects.toThrow('file failed');
  expect(mocks.invoke.mock.calls).toEqual([
    [command, { name }],
    [command, { name }],
  ]);
});

it('forwards terrain removal and propagates failures', async () => {
  let client = new TauriClient();
  mocks.invoke.mockResolvedValueOnce(undefined).mockRejectedValueOnce(new Error('storage failed'));
  await client.removeTerrain('local.terrain');
  await expect(client.removeTerrain('local.terrain')).rejects.toThrow('storage failed');
  expect(mocks.invoke.mock.calls).toEqual([
    ['remove_terrain', { sourceName: 'local.terrain' }],
    ['remove_terrain', { sourceName: 'local.terrain' }],
  ]);
});

it('forwards catalog refresh and propagates failures', async () => {
  let client = new TauriClient();
  mocks.invoke.mockResolvedValueOnce(undefined).mockRejectedValueOnce(new Error('refresh failed'));
  await client.refreshEnrouteCatalog();
  await expect(client.refreshEnrouteCatalog()).rejects.toThrow('refresh failed');
  expect(mocks.invoke.mock.calls).toEqual([
    ['refresh_enroute_catalog'],
    ['refresh_enroute_catalog'],
  ]);
});

it.each([
  ['getEnrouteBasemapUpdates', 'get_enroute_basemap_updates', 'Europe/Malta.mbtiles'],
  ['getEnrouteTerrainUpdates', 'get_enroute_terrain_updates', 'Europe/Malta.terrain'],
] as const)('reads updates through %s and propagates failures', async (method, command, path) => {
  let client = new TauriClient();
  mocks.invoke.mockResolvedValueOnce([path]).mockRejectedValueOnce(new Error('check failed'));
  expect(await client[method]()).toEqual([path]);
  await expect(client[method]()).rejects.toThrow('check failed');
  expect(mocks.invoke.mock.calls).toEqual([[command], [command]]);
});

it('waits for download acceptance and forwards cancellation and command failures', async () => {
  let client = new TauriClient();
  let accepted = Promise.withResolvers<void>();
  mocks.invoke.mockReturnValueOnce(accepted.promise).mockResolvedValue(undefined);
  let finished = vi.fn();
  let paths = ['Europe/Malta.mbtiles', 'Europe/Germany.mbtiles'];
  let submission = client.downloadEnrouteFiles(paths).then(finished);
  await Promise.resolve();
  expect(finished).not.toHaveBeenCalled();
  accepted.resolve();
  await submission;
  expect(finished).toHaveBeenCalledExactlyOnceWith(undefined);
  await client.cancelEnrouteDownload(paths[0]);
  expect(mocks.invoke.mock.calls).toEqual([
    ['download_enroute_files', { paths }],
    ['cancel_enroute_download', { path: paths[0] }],
  ]);
  mocks.invoke.mockRejectedValue(new Error('command failed'));
  await expect(client.downloadEnrouteFiles(paths)).rejects.toThrow('command failed');
  await expect(client.cancelEnrouteDownload(paths[0])).rejects.toThrow('command failed');
});

it('reads installed basemap metadata and propagates read failures', async () => {
  let client = new TauriClient();
  let details = { size: 1234, modifiedAt: 1000 };
  mocks.invoke.mockResolvedValueOnce(details).mockRejectedValueOnce(new Error('read failed'));
  expect(await client.getBasemapFileDetails('enroute/Europe/France.mbtiles')).toEqual(details);
  await expect(client.getBasemapFileDetails('missing')).rejects.toThrow('read failed');
  expect(mocks.invoke.mock.calls).toEqual([
    ['get_basemap_file_details', { sourceName: 'enroute/Europe/France.mbtiles' }],
    ['get_basemap_file_details', { sourceName: 'missing' }],
  ]);
});

it('reads installed terrain metadata and propagates read failures', async () => {
  let client = new TauriClient();
  let details = { size: 1234, modifiedAt: 1000 };
  mocks.invoke.mockResolvedValueOnce(details).mockRejectedValueOnce(new Error('read failed'));
  expect(await client.getTerrainFileDetails('enroute/Europe/France.terrain')).toEqual(details);
  await expect(client.getTerrainFileDetails('missing')).rejects.toThrow('read failed');
  expect(mocks.invoke.mock.calls).toEqual([
    ['get_terrain_file_details', { sourceName: 'enroute/Europe/France.terrain' }],
    ['get_terrain_file_details', { sourceName: 'missing' }],
  ]);
});

it.each(['macos', 'windows'] as const)(
  'reads the trail resource on %s and rejects failed responses',
  async (os) => {
    mockConvertFileSrc(os);
    let origin = os === 'windows' ? 'http://updraft.localhost' : 'updraft://localhost';
    let samples = [{ unixMilliseconds: 1_000 }];
    let fetch = vi
      .fn<typeof globalThis.fetch>()
      .mockResolvedValueOnce(Response.json(samples))
      .mockResolvedValueOnce(new Response(null, { status: 503 }));
    vi.stubGlobal('fetch', fetch);
    mocks.invoke.mockResolvedValue(undefined);
    let client = new TauriClient();
    client.subscribe(() => {});
    mocks.channels[0].onmessage({ type: 'state', mode: 2, topics: [] });

    expect(await client.getTrail(1_000)).toEqual(samples);
    await expect(client.getTrail(-5)).rejects.toThrow('Trail resource request failed with 503');
    expect(fetch.mock.calls).toEqual([
      [`${origin}/trail.json?since=1000&mode=2`],
      [`${origin}/trail.json?since=-5&mode=2`],
    ]);
  },
);

it('returns the URL of a waypoint image with its largest size', () => {
  mockConvertFileSrc('windows');
  let url = new TauriClient().waypointImageUrl('1:0:3', 2, 2340);
  expect(url).toBe('http://updraft.localhost/waypoint-images/1:0:3/2?size=2340');
});

it('reads the profile of the shown replay', async () => {
  let profile = { start: 0, end: 1_000, firstFix: 0, points: [], engineRuns: [] };
  let fetch = vi.fn().mockResolvedValue(Response.json(profile));
  vi.stubGlobal('fetch', fetch);
  let client = new TauriClient();
  mocks.invoke.mockResolvedValue(undefined);
  client.subscribe(() => {});
  mocks.channels[0].onmessage({ type: 'state', mode: 2, topics: [] });

  expect(await client.getReplayProfile()).toEqual(profile);

  let url = 'updraft://localhost/replay-profile.json?mode=2';
  expect(fetch).toHaveBeenCalledExactlyOnceWith(url);
});

it('includes audio only when selected', async () => {
  let client = new TauriClient();
  let name = '2026-12-09T14-03-27Z.pcapng.gz';
  await client.shareDebugRecording(name, true);
  expect(mocks.invoke.mock.calls).toEqual([
    ['share_debug_recording', { name, includeAudio: true }],
  ]);
});

it('delivers the state in one call and then each changed topic', () => {
  mocks.invoke.mockResolvedValue(undefined);
  let onTopics = vi.fn();
  let unsubscribe = new TauriClient().subscribe(onTopics);
  expect(mocks.invoke).toHaveBeenCalledWith('subscribe', { channel: mocks.channels[0] });
  let state = [
    { topic: 'qnh', value: 1013 },
    { topic: 'taskSaveFailed', value: false },
  ];
  let change = { type: 'topic', topic: 'qnh', value: 1000 };

  mocks.channels[0].onmessage({ type: 'state', mode: 0, topics: state });
  mocks.channels[0].onmessage(change);
  mocks.channels[0].onmessage({ type: 'state', mode: 0, topics: state });
  mocks.channels[0].onmessage({ type: 'state', mode: 1, topics: state });
  expect(onTopics.mock.calls).toEqual([
    [state, 'mode'],
    [[change], 'topic'],
    [state, 'seek'],
    [state, 'mode'],
  ]);

  unsubscribe();
  mocks.channels[0].onmessage(change);
  expect(onTopics).toHaveBeenCalledTimes(4);
});

it('names the mode of the latest state in commands', async () => {
  mocks.invoke.mockResolvedValue(undefined);
  let client = new TauriClient();
  client.subscribe(() => {});

  for (let mode of [0, 3]) {
    mocks.channels[0].onmessage({ type: 'state', mode, topics: [] });
    await client.setBugs(10);
    expect(mocks.invoke).toHaveBeenLastCalledWith('set_bugs', { bugs: 10, mode });
  }
});

it('confirms each clock of a replay after the delivery of its topics', () => {
  let replay = (unixMilliseconds: number) => ({
    topic: 'replay',
    value: { fileName: 'Flight.igc', unixMilliseconds, playback: 'playing' },
  });
  let calls: string[] = [];
  mocks.invoke.mockImplementation(async (command: string) => void calls.push(command));
  new TauriClient().subscribe(() => calls.push('topics'));

  mocks.channels[0].onmessage({
    type: 'state',
    mode: 0,
    topics: [{ topic: 'replay', value: null }],
  });
  mocks.channels[0].onmessage({ type: 'state', mode: 1, topics: [replay(1_000)] });
  mocks.channels[0].onmessage({ type: 'topic', ...replay(2_000) });

  let confirm = 'confirm_replay_clock';
  expect(calls).toEqual(['subscribe', 'topics', 'topics', confirm, 'topics', confirm]);
  expect(mocks.invoke.mock.calls.slice(1)).toEqual([
    [confirm, { unixMilliseconds: 1_000, mode: 1 }],
    [confirm, { unixMilliseconds: 2_000, mode: 1 }],
  ]);
});
