import type { ComponentProps } from 'svelte';
import type { AirspaceFrequency, AirspaceTransponderSetting } from '#lib/airspace.js';

import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../app.css';

import AirspaceRadio from './AirspaceRadio.svelte';

const TOWER: AirspaceFrequency = { name: 'TOWER', primary: true, unit: 2, value: '118.805' };
const GUARD: AirspaceFrequency = { unit: 2, value: '121.500' };
const RADAR: AirspaceFrequency = { name: 'RADAR', unit: 2, value: '125.875' };
const ATIS: AirspaceFrequency = { name: 'ATIS', unit: 2, value: '130.655' };
const SQUAWK: AirspaceTransponderSetting = { code: '7000', primary: true };

/** Renders the box and returns each half as its header and its values. */
async function halves(props: ComponentProps<typeof AirspaceRadio>) {
  let { container } = await render(AirspaceRadio, props);
  let text = (element: Element) => element.textContent.replace(/\s+/g, ' ').trim();
  return [...container.querySelectorAll('dl > div')].map((half) => [...half.children].map(text));
}

describe('AirspaceRadio.svelte', () => {
  it('shows the station name, the frequency, and the squawk', async () => {
    expect(await halves({ frequencies: [TOWER], transponderSettings: [SQUAWK] })).toEqual([
      ['TOWER', '118.805 MHz'],
      ['Squawk', '7000'],
    ]);
  });

  it('shows missing values as unavailable', async () => {
    expect(await halves({})).toEqual([
      ['Frequency', '– Unavailable'],
      ['Squawk', '– Unavailable'],
    ]);
  });

  it('uses a general header for a frequency without a name', async () => {
    let [frequency] = await halves({ frequencies: [GUARD] });

    expect(frequency).toEqual(['Frequency', '121.500 MHz']);
  });

  it('shows the primary values in large type and the first value without a primary one', async () => {
    let secondary = { code: '0123', primary: false };

    let primary = await halves({
      frequencies: [GUARD, TOWER],
      transponderSettings: [secondary, SQUAWK],
    });
    expect(primary).toEqual([
      ['TOWER', '118.805 MHz', '121.500'],
      ['Squawk', '7000'],
    ]);

    let first = await halves({ frequencies: [RADAR, GUARD], transponderSettings: [secondary] });
    expect(first).toEqual([
      ['RADAR', '125.875 MHz', '121.500'],
      ['Squawk', '0123'],
    ]);
  });

  it('lists at most two other frequencies', async () => {
    let [two] = await halves({ frequencies: [TOWER, GUARD, RADAR] });
    expect(two).toEqual(['TOWER', '118.805 MHz', '121.500', '125.875 RADAR']);

    let [three] = await halves({ frequencies: [TOWER, GUARD, RADAR, ATIS] });
    expect(three).toEqual(['TOWER', '118.805 MHz', '121.500', '125.875 RADAR', '+1 more']);
  });

  it('fits a narrow screen with long station names', async () => {
    await page.viewport(320, 600);
    let name = 'SCHLEISSHEIM INFORMATION/RADIO';
    await render(AirspaceRadio, {
      frequencies: [
        { ...TOWER, name },
        { ...GUARD, name },
      ],
      transponderSettings: [SQUAWK],
    });

    await expect.element(page.getByText('7000')).toBeVisible();
    expect(document.documentElement.scrollWidth).toBe(320);
  });
});
