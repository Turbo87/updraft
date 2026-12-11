import type { ComponentProps } from 'svelte';
import type { AirspaceFeature } from '#lib/airspace.js';

import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../../app.css';

import { AIRSPACE_BROWSER_FIXTURE } from '#lib/map/airspace.fixture.js';
import AirspaceRow from './AirspaceRow.svelte';

const [CONTROL_ZONE] = AIRSPACE_BROWSER_FIXTURE.features;
const POSITION = { latitudeDegrees: 50.82, longitudeDegrees: 6.17 };

function renderRow(props: Partial<ComponentProps<typeof AirspaceRow>> = {}) {
  return render(AirspaceRow, {
    airspace: CONTROL_ZONE,
    position: POSITION,
    altitudeUnit: 'm',
    locale: 'en',
    ...props,
  });
}

function withProperties(properties: Partial<AirspaceFeature['properties']>): AirspaceFeature {
  return { ...CONTROL_ZONE, properties: { ...CONTROL_ZONE.properties, ...properties } };
}

describe('AirspaceRow.svelte', () => {
  it('links to the airspace details', async () => {
    await renderRow();

    await expect
      .element(page.getByRole('link', { name: /Düsseldorf CTR/ }))
      .toHaveAttribute('href', '/airspaces/1:0:0');
  });

  it('names the warning level', async () => {
    let { rerender } = await renderRow({ warning: 'approaching' });
    let link = page.getByRole('link');
    await expect.element(link).toHaveTextContent(/^Airspace warning: approaching/);

    await rerender({ warning: undefined });
    await expect.element(link).not.toHaveTextContent('warning');
  });

  it('shows the class, the type and the primary frequency', async () => {
    await renderRow({
      airspace: withProperties({
        frequencies: [
          { unit: 2, value: '121.500' },
          { unit: 2, value: '123.450', primary: true },
        ],
      }),
    });

    await expect.element(page.getByText('D', { exact: true })).toBeVisible();
    await expect
      .element(page.getByText('Control zone · 123.450 MHz', { exact: true }))
      .toBeVisible();
  });

  it('shows the first frequency without a primary frequency', async () => {
    await renderRow({
      airspace: withProperties({
        frequencies: [
          { unit: 2, value: '121.500' },
          { unit: 2, value: '123.450' },
        ],
      }),
    });

    await expect
      .element(page.getByText('Control zone · 121.500 MHz', { exact: true }))
      .toBeVisible();
  });

  it('shows no class for an unclassified airspace and no frequency without one', async () => {
    await renderRow({ airspace: withProperties({ icaoClass: 8, frequencies: undefined }) });

    await expect
      .element(page.getByRole('link'))
      .toHaveAccessibleName(/^Düsseldorf CTR Control zone Upper/);
  });

  it('shows a placeholder name for an unnamed airspace', async () => {
    await renderRow({ airspace: withProperties({ name: undefined }) });

    await expect.element(page.getByText('Unnamed airspace')).toBeVisible();
  });

  it('shows the vertical limits', async () => {
    await renderRow({ altitudeUnit: 'ft' });

    await expect.element(page.getByText('5000 ft', { exact: true })).toBeVisible();
    await expect.element(page.getByText('GND')).toBeVisible();
  });

  it('shows the airspace outline', async () => {
    let { container } = await renderRow();

    expect(container.querySelector('svg path')).toBeInTheDocument();
  });
});
