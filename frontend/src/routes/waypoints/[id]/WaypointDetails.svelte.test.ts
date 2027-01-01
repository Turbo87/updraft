import { expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../app.css';

import { withViewport } from '#lib/viewport.fixture.js';
import WaypointDetails from './WaypointDetails.svelte';

const properties = {
  id: '1:0:0',
  sourceName: 'local.cup',
  name: 'Field',
  kind: 2,
  elevationMeters: 304.8,
  runwayDirection: 90,
  runwayLengthMeters: 800,
  runwayWidthMeters: 30,
  frequency: '123.500',
  notes: 'First line\nSecond line',
};

it('shows source data and converts elevation to the selected unit', async () => {
  await render(WaypointDetails, {
    waypoint: { type: 'Feature', geometry: { type: 'Point', coordinates: [6, 50] }, properties },
    altitudeUnit: 'ft',
    imageUrl: () => '',
    onBack: () => {},
  });
  await expect.element(page.getByRole('heading', { name: 'Field' })).toBeVisible();
  await expect.element(page.getByText('Grass airfield')).toBeVisible();
  await expect.element(page.getByText('1000 ft MSL')).toBeVisible();
  await expect.element(page.getByText('From the terrain')).not.toBeInTheDocument();
  await expect.element(page.getByText('090°')).toBeVisible();
  await expect.element(page.getByText('800 m')).toBeVisible();
  await expect.element(page.getByText('30 m')).toBeVisible();
  await expect.element(page.getByText('123.500 MHz')).toBeVisible();
  await expect.element(page.getByText('local.cup')).toBeVisible();
  expect([...document.querySelectorAll('dt')].map((term) => term.textContent)).toEqual([
    'Elevation',
    'Frequency',
    'Runway direction',
    'Runway length',
    'Runway width',
    'Notes',
    'Coordinates',
    'Source file',
  ]);
  await expect.element(page.getByText('First line Second line')).toBeVisible();
});

it('shows the terrain elevation and its source when it replaces the one from the file', async () => {
  let elevations = { elevationMeters: 0, terrainElevationMeters: 1649.2 };
  await render(WaypointDetails, {
    waypoint: {
      type: 'Feature',
      geometry: { type: 'Point', coordinates: [28.39, -26.08] },
      properties: { ...properties, ...elevations },
    },
    altitudeUnit: 'm',
    imageUrl: () => '',
    onBack: () => {},
  });
  await expect.element(page.getByText('1649 m MSL')).toBeVisible();
  await expect.element(page.getByText('From the terrain. The file says 0 m.')).toBeVisible();
});

it('shows the terrain elevation and its source when the file has no elevation', async () => {
  let elevations = { elevationMeters: undefined, terrainElevationMeters: 1649.2 };
  await render(WaypointDetails, {
    waypoint: {
      type: 'Feature',
      geometry: { type: 'Point', coordinates: [28.39, -26.08] },
      properties: { ...properties, ...elevations },
    },
    altitudeUnit: 'm',
    imageUrl: () => '',
    onBack: () => {},
  });
  await expect.element(page.getByText('1649 m MSL')).toBeVisible();
  await expect
    .element(page.getByText('From the terrain. The file has no elevation.'))
    .toBeVisible();
});

it('shows a dash when the elevation is not known', async () => {
  await render(WaypointDetails, {
    waypoint: {
      type: 'Feature',
      geometry: { type: 'Point', coordinates: [28.39, -26.08] },
      properties: { ...properties, elevationMeters: undefined },
    },
    altitudeUnit: 'm',
    imageUrl: () => '',
    onBack: () => {},
  });
  await expect.element(page.getByText('–', { exact: true })).toBeVisible();
  await expect.element(page.getByText('MSL')).not.toBeInTheDocument();
  await expect.element(page.getByText('From the terrain')).not.toBeInTheDocument();
});

it('omits runway, radio, and notes when the source does not supply them', async () => {
  await render(WaypointDetails, {
    waypoint: {
      type: 'Feature',
      geometry: { type: 'Point', coordinates: [6, 50] },
      properties: {
        id: '1:0:0',
        sourceName: 'a.cup',
        name: 'Peak',
        kind: 7,
        elevationMeters: 100,
        frequency: '',
        notes: '',
      },
    },
    altitudeUnit: 'm',
    imageUrl: () => '',
    onBack: () => {},
  });
  await expect.element(page.getByText('Mountain top')).toBeVisible();
  await expect.element(page.getByText('100 m MSL')).toBeVisible();
  await expect.element(page.getByText('Runway direction')).not.toBeInTheDocument();
  await expect.element(page.getByText('Frequency')).not.toBeInTheDocument();
});

it.each([undefined, 0])('omits unset runway dimensions (%s)', async (dimension) => {
  await render(WaypointDetails, {
    waypoint: {
      type: 'Feature',
      geometry: { type: 'Point', coordinates: [6, 50] },
      properties: {
        ...properties,
        runwayDirection: 0,
        runwayLengthMeters: dimension,
        runwayWidthMeters: dimension,
      },
    },
    altitudeUnit: 'm',
    imageUrl: () => '',
    onBack: () => {},
  });
  await expect.element(page.getByText('Runway length')).not.toBeInTheDocument();
  await expect.element(page.getByText('Runway width')).not.toBeInTheDocument();
  await expect.element(page.getByText('000°', { exact: true })).toBeVisible();
});

it('selects the displayed waypoint for navigation', async () => {
  let selected = false;
  await render(WaypointDetails, {
    waypoint: { type: 'Feature', geometry: { type: 'Point', coordinates: [6, 50] }, properties },
    altitudeUnit: 'm',
    imageUrl: () => '',
    onBack: () => {},
    onNavigate: () => {
      selected = true;
    },
  });
  await page.getByRole('button', { name: 'Navigate to waypoint' }).click();
  expect(selected).toBe(true);
});

it('shows the images below the notes, and a message for an image that cannot be shown', async () => {
  let canvas = document.createElement('canvas');
  canvas.width = 2000;
  canvas.height = 4000;
  let urls = [canvas.toDataURL(), 'data:image/png;base64,AAAA'];
  let requests: [string, number, number][] = [];
  await render(WaypointDetails, {
    waypoint: {
      type: 'Feature',
      geometry: { type: 'Point', coordinates: [6, 50] },
      properties: { ...properties, imageCount: 2 },
    },
    altitudeUnit: 'm',
    imageUrl: (id, index, size) => {
      requests.push([id, index, size]);
      return urls[index];
    },
    onBack: () => {},
  });

  let terms = [...document.querySelectorAll('dt')].map((term) => term.textContent);
  expect(terms.slice(-4)).toEqual(['Notes', 'Images', 'Coordinates', 'Source file']);
  let size = Math.ceil(Math.max(screen.width, screen.height) * devicePixelRatio);
  expect(requests).toEqual([
    ['1:0:0', 0, size],
    ['1:0:0', 1, size],
  ]);

  await expect.element(page.getByText('Could not show this image.')).toBeVisible();
  let image = page.getByRole('img', { name: 'Image 1' });
  await expect.element(image).toBeVisible();
  await expect.element(page.getByRole('img', { name: 'Image 2' })).not.toBeInTheDocument();
});

it('fits a tall image between the header and the actions', async () => {
  let canvas = document.createElement('canvas');
  canvas.width = 500;
  canvas.height = 1000;
  await withViewport(async () => {
    await page.viewport(414, 600);
    await render(WaypointDetails, {
      waypoint: {
        type: 'Feature',
        geometry: { type: 'Point', coordinates: [6, 50] },
        properties: { ...properties, imageCount: 1 },
      },
      altitudeUnit: 'm',
      imageUrl: () => canvas.toDataURL(),
      onBack: () => {},
      onNavigate: () => {},
    });
    let image = page.getByRole('img', { name: 'Image 1' });
    let bars = ['header', 'footer'].map((bar) => document.querySelector<HTMLElement>(bar)!);
    let space = window.innerHeight - bars[0].offsetHeight - bars[1].offsetHeight;
    await expect.poll(() => image.element().clientHeight).toBe(space);
    expect(image.element().clientWidth).toBeCloseTo(space / 2, 0);
  });
});
