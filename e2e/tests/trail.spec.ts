import type { Page } from '@playwright/test';
import type { GeoJSONSource } from 'maplibre-gl';
import type { Trail } from '#lib/protocol/generated/Trail';

import { expect } from '@playwright/test';

import { RECORDING_START, test, trailSample } from './app';

test('restores the trail after a reload and continues it with topic samples', async ({
  page,
  app,
}) => {
  await app.open('/');
  for (let seconds of [0, 1, 2]) {
    await app.emit({ topic: 'trail', value: trail(seconds) });
  }
  await expect.poll(() => readTrailIds(page)).toEqual([1, 2]);

  await page.reload();
  await page.waitForFunction(() => '__updraftFake' in window);
  await app.setFlightRecording([0, 1, 2].map(trailSample));
  await app.emit({ topic: 'trail', value: trail(2) });
  await expect.poll(() => readTrailIds(page)).toEqual([1, 2]);

  await app.emit({ topic: 'trail', value: trail(3) });
  await expect.poll(() => readTrailIds(page)).toEqual([1, 2, 3]);
});

function trail(seconds: number): Trail {
  return {
    recordingStart: RECORDING_START,
    sample: trailSample(seconds),
    maxAltitudeMslMeters: 1_000,
    maxAltitudeAglMeters: 800,
  };
}

/** Returns the trail segment ids in seconds after the recording start. */
async function readTrailIds(page: Page): Promise<number[] | null> {
  let ids = await page.evaluate(async () => {
    let source = window.__updraftApp?.mapState.map?.getSource<GeoJSONSource>('trail');
    let data = await source?.getData();
    return data?.type === 'FeatureCollection' ? data.features.map(({ id }) => Number(id)) : null;
  });
  return ids && ids.map((id) => (id - RECORDING_START) / 1_000);
}
