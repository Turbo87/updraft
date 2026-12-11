import type { ComponentProps } from 'svelte';

import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';

import '../../../../app.css';

import AirspaceRelation from './AirspaceRelation.svelte';

const PROPS: ComponentProps<typeof AirspaceRelation> = {
  horizontalDistance: { meters: 3210, stale: false },
  vertical: { position: 'below', meters: 320.4, stale: false },
  altitudeUnit: 'm',
  distanceUnit: 'km',
};

/** Renders the box and returns the text of its horizontal and vertical values. */
async function values(props: Partial<typeof PROPS> = {}) {
  let { container } = await render(AirspaceRelation, { ...PROPS, ...props });
  return [...container.querySelectorAll('dl > div')].map((row) =>
    row.textContent.replace(/\s+/g, ' ').trim(),
  );
}

describe('AirspaceRelation.svelte', () => {
  it('shows the distances in the selected units', async () => {
    expect(await values()).toEqual(['Horizontal 3.2 km', 'Vertical 320 m below']);
    expect(
      await values({
        altitudeUnit: 'ft',
        distanceUnit: 'nm',
        vertical: { position: 'above', meters: 320.4, stale: false },
      }),
    ).toEqual(['Horizontal 1.7 nm', 'Vertical 1051 ft above']);
  });

  it('shows that the ownship is inside', async () => {
    expect(
      await values({
        horizontalDistance: { meters: 0, stale: false },
        vertical: { position: 'inside', stale: false },
      }),
    ).toEqual(['Horizontal Inside', 'Vertical Inside']);
  });

  it('shows unknown values as unavailable', async () => {
    expect(await values({ horizontalDistance: null, vertical: null })).toEqual([
      'Horizontal – Unavailable',
      'Vertical – Unavailable',
    ]);
  });

  it('marks stale values', async () => {
    let { container } = await render(AirspaceRelation, {
      ...PROPS,
      horizontalDistance: { meters: 3210, stale: true },
      vertical: { position: 'below', meters: 320, stale: true },
    });
    let stale = [...container.querySelectorAll('.stale')].map((value) =>
      value.textContent.replace(/\s+/g, ' ').trim(),
    );
    expect(stale).toEqual(['3.2 km Stale', '320 m below Stale']);
  });

  it('marks a stale inside value', async () => {
    let { container } = await render(AirspaceRelation, {
      ...PROPS,
      horizontalDistance: { meters: 0, stale: true },
    });
    let stale = [...container.querySelectorAll('.stale')].map((value) =>
      value.textContent.replace(/\s+/g, ' ').trim(),
    );
    expect(stale).toEqual(['Inside Stale']);
  });

  it('names the warning level', async () => {
    let { container, rerender } = await render(AirspaceRelation, { ...PROPS, warning: 'near' });
    expect(container).toHaveTextContent(/^Airspace warning: near/);

    await rerender({ warning: undefined });
    expect(container).not.toHaveTextContent('warning');
  });

  it('shows all parts of a warning in the text color of the level', async () => {
    let { container } = await render(AirspaceRelation, {
      ...PROPS,
      horizontalDistance: null,
      vertical: { position: 'below', meters: 320, stale: true },
      warning: 'near',
    });
    let parts = [...container.querySelectorAll('.icon, .unavailable, .stale, .unit, .position')];
    expect(parts).toHaveLength(6);
    let color = getComputedStyle(container.querySelector('dl')!).color;
    for (let part of parts) expect(part).toHaveStyle({ color });
  });
});
