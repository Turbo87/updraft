import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';

import '../app.css';

import { airspaceOutline } from './airspace-outline';
import AirspaceOutline from './AirspaceOutline.svelte';
import { airspaceOutlineColor } from './map/airspace-style';
import { AIRSPACE_BROWSER_FIXTURE } from './map/airspace.fixture';
import { COLOR_BLUE_700, COLOR_RED_600, COLOR_YELLOW_400 } from './map/colors.generated';

const [CONTROL_ZONE] = AIRSPACE_BROWSER_FIXTURE.features;
const POSITION = { latitudeDegrees: 50.82, longitudeDegrees: 6.17 };

describe('AirspaceOutline.svelte', () => {
  it('draws the outline in the map color and marks the selected position', async () => {
    let { container } = await render(AirspaceOutline, {
      geometry: CONTROL_ZONE.geometry,
      type: CONTROL_ZONE.properties.type,
      icaoClass: CONTROL_ZONE.properties.icaoClass,
      position: POSITION,
    });

    let outline = airspaceOutline(CONTROL_ZONE.geometry, POSITION)!;
    let shape = container.querySelector('svg path');
    expect(container.querySelector('svg')).toHaveAttribute('aria-hidden', 'true');
    expect(shape).toHaveAttribute('d', outline.path);
    expect(shape).toHaveAttribute('stroke', airspaceOutlineColor(CONTROL_ZONE.properties.type));
    let point = container.querySelector('svg circle');
    expect([point?.getAttribute('cx'), point?.getAttribute('cy')]).toEqual(
      outline.point.map(String),
    );
  });

  it.each([
    { name: 'a CTR', type: 4, icaoClass: 3, fill: COLOR_RED_600, opacity: '0.2' },
    { name: 'a gliding sector', type: 21, icaoClass: 8, fill: COLOR_YELLOW_400, opacity: '0.25' },
    { name: 'a class C airspace', type: 0, icaoClass: 2, fill: COLOR_BLUE_700, opacity: '0.2' },
    { name: 'a FIR', type: 10, icaoClass: 8, fill: 'none', opacity: null },
  ])('fills $name with the band of the map', async ({ type, icaoClass, fill, opacity }) => {
    let { container } = await render(AirspaceOutline, {
      geometry: CONTROL_ZONE.geometry,
      type,
      icaoClass,
      position: POSITION,
    });

    let shape = container.querySelector('svg path');
    expect([shape?.getAttribute('fill'), shape?.getAttribute('fill-opacity')]).toEqual([
      fill,
      opacity,
    ]);
  });

  it('draws nothing for a geometry without a polygon', async () => {
    let { container } = await render(AirspaceOutline, {
      geometry: { type: 'Point', coordinates: [6.17, 50.82] },
      type: CONTROL_ZONE.properties.type,
      icaoClass: CONTROL_ZONE.properties.icaoClass,
      position: POSITION,
    });

    expect(container.querySelector('svg')).toBeNull();
  });
});
