import { clearMocks, mockConvertFileSrc } from '@tauri-apps/api/mocks';
import { addProtocol, removeProtocol } from 'maplibre-gl';
import { afterEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';

import { MapState } from '#lib/map-state.svelte.js';
import { MAP_WAIT_TIMEOUT, mapProps } from './map.fixture';
import Map from './Map.svelte';

vi.mock('./style/positron.json', () => ({
  default: {
    version: 8,
    sources: {},
    layers: [
      { id: 'water', type: 'background' },
      { id: 'waterway', type: 'background' },
    ],
  },
}));

afterEach(() => {
  removeProtocol('updraft');
  clearMocks();
});

it.each([
  [4, ['overview/7']],
  [5.4, ['overview/7']],
  [5.6, ['7']],
])('at zoom %s, the relief uses the tiles %s', async (zoom, expected) => {
  mockConvertFileSrc('macos');
  let requested = new Set<string>();
  addProtocol('updraft', async ({ url }) => {
    let [, path] = url.match(/^updraft:\/\/localhost\/terrain\/0\/(.*)$/) ?? [];
    if (path?.endsWith('metadata.json')) {
      let tileSize = path.startsWith('overview/') ? 64 : 256;
      return {
        data: { tilejson: '3.0.0', encoding: 'terrarium', tileSize, minzoom: 7, maxzoom: 7 },
      };
    }
    if (path) requested.add(path.replace(/\/\d+\/\d+\.webp$/, ''));
    return { data: new ArrayBuffer(0) };
  });
  let mapState = new MapState();
  mapState.followMode = false;
  mapState.zoom = zoom;

  await render(Map, { ...mapProps(mapState), testMode: false });
  await vi.waitFor(() => expect(mapState.map?.loaded()).toBe(true), MAP_WAIT_TIMEOUT);

  await vi.waitFor(() => expect([...requested]).toEqual(expected), MAP_WAIT_TIMEOUT);
});
