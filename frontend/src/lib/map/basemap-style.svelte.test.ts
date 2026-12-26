import { clearMocks, mockConvertFileSrc } from '@tauri-apps/api/mocks';
import { addProtocol, AJAXError, Map as MapLibreMap, removeProtocol } from 'maplibre-gl';
import { afterEach, expect, it, vi } from 'vitest';

import 'svelte-maplibre-gl/vite';

import { getBasemapStyle } from './basemap-style';
import { MAP_WAIT_TIMEOUT, pointTile } from './map.fixture';

let map: MapLibreMap | undefined;

afterEach(() => {
  map?.remove();
  removeProtocol('updraft');
  clearMocks();
});

it('shows the world map where no installed file has a tile', async () => {
  mockConvertFileSrc('macos');
  addProtocol('updraft', async ({ url }) => {
    if (url.endsWith('/5/16/10.pbf')) return { data: pointTile(7) };
    throw new AJAXError(404, 'Not Found', url, new Blob());
  });
  let { openmaptiles } = getBasemapStyle(false, window.location.origin, 0).sources;
  let container = document.createElement('div');
  container.style.cssText = 'width: 200px; height: 200px';
  document.body.append(container);
  map = new MapLibreMap({
    container,
    // The center of the tile 5/16/10.
    center: [5.625, 52.483],
    zoom: 11,
    style: {
      version: 8,
      sources: { openmaptiles },
      layers: [{ id: 'test', type: 'circle', source: 'openmaptiles', 'source-layer': 'test' }],
    },
  });

  await vi.waitFor(
    () => expect(map!.queryRenderedFeatures().map(({ id }) => id)).toEqual([7]),
    MAP_WAIT_TIMEOUT,
  );
});
