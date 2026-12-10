import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { withViewport } from '#lib/viewport.fixture.js';

import '../app.css';

import NearbyAirspaces from '../routes/nearby/[latitude]/[longitude]/NearbyAirspaces.svelte';
import NearbyTraffic from '../routes/nearby/[latitude]/[longitude]/NearbyTraffic.svelte';
import NearbyWaypoints from '../routes/nearby/[latitude]/[longitude]/NearbyWaypoints.svelte';
import { trafficTarget } from './traffic.fixture';

const position = { latitudeDegrees: 50.82, longitudeDegrees: 6.18 };

describe('Nearby result cards', () => {
  it.each([
    [413, false],
    [544, false],
    [915, false],
    [413, true],
    [544, true],
    [915, true],
  ])(
    'keeps all Nearby supporting states responsive at %s px (loading: %s)',
    async (width, loading) => {
      await withViewport(async (root) => {
        await page.viewport(width, 600);
        root.style.setProperty('--safe-area-left', '24px');
        root.style.setProperty('--safe-area-right', '12px');
        await render(NearbyAirspaces, {
          locale: 'en',
          result: loading ? { type: 'loading' } : { type: 'ready', items: [] },
        });
        await render(NearbyTraffic, {
          locale: 'en',
          ownship: null,
          result: loading ? { type: 'loading' } : { type: 'ready', items: [] },
          units: { altitude: 'm', distance: 'km', speed: 'km/h', verticalSpeed: 'm/s' },
        });
        await render(NearbyWaypoints, {
          altitudeUnit: 'm',
          result: loading ? { type: 'loading' } : { type: 'ready', items: [] },
        });
        let messages = [...document.querySelectorAll('.empty-results')];
        expect(messages.map((message) => message.textContent)).toEqual(
          loading
            ? ['Loading airspaces…', 'Loading traffic…', 'Loading waypoints…']
            : [
                'No airspace at this position.',
                'No traffic at this position.',
                'No nearby waypoints.',
              ],
        );
        for (let message of messages) {
          expect(getComputedStyle(message.parentElement!).borderRadius).toBe(
            width <= 544 ? '0px' : '12px',
          );
          expect([
            getComputedStyle(message).paddingLeft,
            getComputedStyle(message).paddingRight,
          ]).toEqual(width <= 544 ? ['44px', '32px'] : ['20px', '20px']);
        }
      });
    },
  );

  it.each([413, 915])('uses responsive surfaces around all three lists at %s px', async (width) => {
    await withViewport(async () => {
      await page.viewport(width, 600);
      await render(NearbyAirspaces, {
        locale: 'en',
        result: { type: 'ready', items: [{ id: '1:0', name: 'Test CTR', type: 4, icaoClass: 3 }] },
      });
      await render(NearbyWaypoints, {
        altitudeUnit: 'm',
        result: {
          type: 'ready',
          items: [
            {
              type: 'Feature',
              geometry: { type: 'Point', coordinates: [6.18, 50.82] },
              properties: {
                id: 'test:0',
                sourceName: 'test.cup',
                name: 'Test airfield',
                kind: 2,
                elevationMeters: 60,
                frequency: '',
                notes: '',
              },
            },
          ],
        },
      });
      await render(NearbyTraffic, {
        locale: 'en',
        ownship: null,
        result: {
          type: 'ready',
          items: [
            {
              id: 'flarm:ABC123',
              target: trafficTarget('flarm:ABC123', { position, altitudeMslMeters: 1200 }),
              available: true,
            },
          ],
        },
        units: { altitude: 'm', distance: 'km', speed: 'km/h', verticalSpeed: 'm/s' },
      });
      let lists = page.getByRole('list').all();
      expect(lists).toHaveLength(3);
      for (let list of lists) {
        let element = list.element();
        expect(getComputedStyle(element).boxShadow).toBe('none');
        expect(getComputedStyle(element.parentElement!).borderRadius).toBe(
          width < 544 ? '0px' : '12px',
        );
        expect(element.querySelectorAll('a')).toHaveLength(1);
        let link = element.querySelector('a')!;
        link.focus();
        expect(getComputedStyle(link).outlineStyle).toBe('solid');
        expect(getComputedStyle(link).outlineOffset).toBe('-2px');
      }
    });
  });
});
