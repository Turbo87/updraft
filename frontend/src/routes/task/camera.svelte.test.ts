import { Map } from 'maplibre-gl';
import { expect, it } from 'vitest';

import { MapState } from '#lib/map-state.svelte.js';
import { releaseCamera } from './camera';

it('leaves no padding behind when the padding of a control sheet still animates away', () => {
  let container = document.createElement('div');
  container.style.cssText = 'width: 780px; height: 360px';
  document.body.append(container);
  let map = new Map({
    container,
    style: { version: 8, sources: {}, layers: [] },
    center: [6.2, 50.8],
  });
  map.setPadding({ top: 0, right: 0, bottom: 0, left: 300 });
  map.easeTo({ padding: { top: 0, right: 0, bottom: 0, left: 0 }, duration: 60_000 });

  let restore = releaseCamera(map, new MapState());
  map.jumpTo({ center: [10, 52], padding: { top: 0, right: 0, bottom: 200, left: 0 } });
  restore();
  expect(map.getPadding()).toEqual({ top: 0, right: 0, bottom: 0, left: 0 });
  expect(map.getCenter().lng).toBeCloseTo(6.2, 6);
  map.remove();
});
