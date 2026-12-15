import type { ComponentProps } from 'svelte';

import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { glidePerformanceFixture } from '#lib/glide-performance.fixture.js';
import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { metricUnits } from '#lib/settings.fixture.js';
import PerformanceSheet from './PerformanceSheet.svelte';

const sheet = page.getByRole('region', { name: 'Performance' });

function props() {
  return {
    performance: glidePerformanceFixture(),
    units: metricUnits,
    setMacCready: vi.fn().mockResolvedValue(undefined),
    setBugs: vi.fn().mockResolvedValue(undefined),
    onCoveredArea: () => {},
    onClose: () => {},
  } satisfies ComponentProps<typeof PerformanceSheet>;
}

function button(name: string) {
  return page.getByRole('button', { name, exact: true });
}

afterEach(() => applyLocaleSetting('en'));

describe('PerformanceSheet.svelte', () => {
  it('uses the decimal comma in German', async () => {
    applyLocaleSetting('de');
    let performance = glidePerformanceFixture({
      macCready: 1.3,
      wingLoadingKilogramsPerSquareMeter: 46.54,
    });
    render(PerformanceSheet, { ...props(), performance });
    let region = page.getByRole('region', { name: 'Flugleistung' });
    await expect.element(region).toHaveTextContent('MC 1,3 m/s');
    await expect.element(region).toHaveTextContent('46,5 kg/m²');
    await expect.element(button('MC um 0,1 m/s erhöhen')).toBeVisible();
  });

  it.each([
    ['m/s', '1.5 m/s', '0.1 m/s', 1.6, '0.5 m/s', 2.1],
    ['kt', '2.9 kt', '0.2 kt', (3.1 * 1852) / 3600, '1 kt', (4.1 * 1852) / 3600],
    ['ft/min', 'ft/min 295', '20 ft/min', (315 * 0.3048) / 60, '100 ft/min', (415 * 0.3048) / 60],
  ] as const)(
    'changes MC in steps for %s',
    async (verticalSpeed, shown, small, afterSmall, large, afterLarge) => {
      let { setMacCready, ...others } = props();
      let performance = glidePerformanceFixture({ macCready: 1.5 });
      render(PerformanceSheet, {
        ...others,
        performance,
        units: { ...metricUnits, verticalSpeed },
        setMacCready,
      });
      await expect.element(sheet).toHaveTextContent(`MC ${shown}`);

      await button(`Increase MC by ${small}`).click();
      expect(setMacCready).toHaveBeenLastCalledWith(expect.closeTo(afterSmall, 10));
      await button(`Increase MC by ${large}`).click();
      expect(setMacCready).toHaveBeenLastCalledWith(expect.closeTo(afterLarge, 10));
    },
  );

  it('stops MC at zero', async () => {
    let { setMacCready, ...others } = props();
    let performance = glidePerformanceFixture({ macCready: 0.3 });
    render(PerformanceSheet, { ...others, performance, setMacCready });

    await button('Decrease MC by 0.5 m/s').click();
    expect(setMacCready).toHaveBeenLastCalledWith(0);
    await expect.element(button('Decrease MC by 0.1 m/s')).toBeDisabled();
    await expect.element(button('Decrease MC by 0.5 m/s')).toBeDisabled();
  });

  it('changes bugs in steps of 5 % from 0 % to 50 %', async () => {
    let { setBugs, ...others } = props();
    let performance = glidePerformanceFixture({ bugs: 40 });
    let view = await render(PerformanceSheet, { ...others, performance, setBugs });
    await expect.element(sheet).toHaveTextContent('Bugs 40 %');
    await button('Increase Bugs by 5 %').click();
    expect(setBugs).toHaveBeenLastCalledWith(45);
    await button('Increase Bugs by 5 %').click();
    expect(setBugs).toHaveBeenLastCalledWith(50);
    await expect.element(button('Increase Bugs by 5 %')).toBeDisabled();

    await view.rerender({ performance: glidePerformanceFixture() });
    await expect.element(button('Decrease Bugs by 5 %')).toBeDisabled();
  });

  it('shows the figures in the display units', async () => {
    let performance = glidePerformanceFixture({
      speedToFlyMetersPerSecond: 40,
      glideRatio: 37.4,
      wingLoadingKilogramsPerSquareMeter: 46.54,
    });
    let view = await render(PerformanceSheet, { ...props(), performance });
    await expect.element(sheet).toHaveTextContent(/STF 144 km\/h .*37 Load 46\.5 kg\/m²/);

    let units = { ...metricUnits, speed: 'kt', wingLoading: 'lb/ft²' } as const;
    await view.rerender({ units });
    await expect.element(sheet).toHaveTextContent(/STF 78 kt .*37 Load 9\.53 lb\/ft²/);
  });

  it('shows dashes for missing figures', async () => {
    let performance = glidePerformanceFixture({
      speedToFlyMetersPerSecond: null,
      glideRatio: null,
      wingLoadingKilogramsPerSquareMeter: null,
    });
    render(PerformanceSheet, { ...props(), performance });
    await expect.element(sheet).toHaveTextContent(/STF – .*– Load –/);
  });

  it.each([
    ['MC', 'setMacCready', 'Increase MC by 0.1 m/s', 'Could not change MC.'],
    ['bugs', 'setBugs', 'Increase Bugs by 5 %', 'Could not change bugs.'],
  ])('shows an error after a failed change of %s', async (_, command, name, message) => {
    let fail = vi.fn().mockRejectedValue(new Error('driver stopped'));
    render(PerformanceSheet, { ...props(), [command]: fail });
    await button(name).click();
    await expect.element(page.getByRole('alert')).toHaveTextContent(message);
  });
});
