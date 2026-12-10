import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';

import '../app.css';

import { airspaceOutline } from './airspace-outline';
import AirspaceOutline from './AirspaceOutline.svelte';
import { airspaceOutlineColor } from './map/airspace-style';
import { AIRSPACE_BROWSER_FIXTURE } from './map/airspace.fixture';

const [CONTROL_ZONE] = AIRSPACE_BROWSER_FIXTURE.features;
const POSITION = { latitudeDegrees: 50.82, longitudeDegrees: 6.17 };

describe('AirspaceOutline.svelte', () => {
  it('draws the outline in the map color and marks the selected position', async () => {
    let { container } = await render(AirspaceOutline, {
      geometry: CONTROL_ZONE.geometry,
      type: CONTROL_ZONE.properties.type,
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

  it('draws nothing for a geometry without a polygon', async () => {
    let { container } = await render(AirspaceOutline, {
      geometry: { type: 'Point', coordinates: [6.17, 50.82] },
      type: CONTROL_ZONE.properties.type,
      position: POSITION,
    });

    expect(container.querySelector('svg')).toBeNull();
  });
});
