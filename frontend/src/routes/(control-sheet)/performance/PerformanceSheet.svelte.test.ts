import type { ComponentProps } from 'svelte';

import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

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
    useAutomaticMacCready: vi.fn().mockResolvedValue(undefined),
    setBugs: vi.fn().mockResolvedValue(undefined),
    setWater: vi.fn().mockResolvedValue(undefined),
    setTankWater: vi.fn().mockResolvedValue(undefined),
    setWaterDump: vi.fn().mockResolvedValue(undefined),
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
      water: [
        { name: 'Flügel', capacityLiters: 175.5, liters: 100 },
        { name: 'Heck', capacityLiters: 5.2, liters: 2.8 },
      ],
    });
    render(PerformanceSheet, { ...props(), performance });
    let region = page.getByRole('region', { name: 'Flugleistung' });
    await expect.element(region).toHaveTextContent('MC 1,3 m/s');
    await expect.element(region).toHaveTextContent('46,5 kg/m²');
    await expect.element(region).toHaveTextContent('/ 180,7 L');
    await expect.element(button('MC um 0,1 m/s erhöhen')).toBeVisible();
    await button('Einzelne Tanks').click();
    await expect.element(region).toHaveTextContent('Heck 2,8 / 5,2 L');
    await expect.element(button('Heck um 0,5 L erhöhen')).toBeVisible();
  });

  it.each([
    ['m/s', '1.5 m/s', '0.1 m/s', 1.6, '0.5 m/s', 2.1],
    ['kt', '2.9 kt', '0.2 kt', (3.1 * 1852) / 3600, '1 kt', (4.1 * 1852) / 3600],
    ['ft/min', '295 ft/min', '20 ft/min', (315 * 0.3048) / 60, '100 ft/min', (415 * 0.3048) / 60],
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

  it('turns the automatic MC on and off', async () => {
    let { setMacCready, useAutomaticMacCready, ...others } = props();
    let performance = glidePerformanceFixture({ macCready: 1.5 });
    let view = await render(PerformanceSheet, {
      ...others,
      performance,
      setMacCready,
      useAutomaticMacCready,
    });
    let automatic = page.getByRole('switch', { name: 'Automatic MC' });
    await expect.element(automatic).not.toBeChecked();
    await expect.element(sheet).toHaveTextContent('Manual');
    await automatic.click();
    expect(useAutomaticMacCready).toHaveBeenCalledOnce();

    performance = glidePerformanceFixture({ macCready: 1.8, macCreadySource: 'climbs' });
    await view.rerender({ performance });
    await expect.element(automatic).toBeChecked();
    await expect.element(sheet).toHaveTextContent('Auto');
    await automatic.click();
    expect(setMacCready).toHaveBeenCalledExactlyOnceWith(1.8);
  });

  it('shows an error after a failed change of the automatic MC', async () => {
    let useAutomaticMacCready = vi.fn().mockRejectedValue(new Error('driver stopped'));
    render(PerformanceSheet, { ...props(), useAutomaticMacCready });
    let automatic = page.getByRole('switch', { name: 'Automatic MC' });
    await automatic.click();
    await expect.element(page.getByRole('alert')).toHaveTextContent('Could not change MC.');
    await expect.element(automatic).not.toBeChecked();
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

  describe('water', () => {
    let water = [
      { name: 'Wing', capacityLiters: 150, liters: 100 },
      { name: 'Outer wing', capacityLiters: 40, liters: 10 },
      { name: 'Tail', capacityLiters: 5.8, liters: 3 },
    ];
    let bar = page.getByRole('slider', { name: 'Water' });

    /** Moves the pointer to each of `changes`, in liters from the start of the drag. */
    function drag(element: Element, capacity: number, changes: number[]) {
      let { left, top, width } = element.getBoundingClientRect();
      let start = left + width / 2;
      let send = (type: string, clientX: number) =>
        element.dispatchEvent(
          new PointerEvent(type, { clientX, clientY: top + 10, pointerId: 1, bubbles: true }),
        );
      element.setPointerCapture = () => {};
      send('pointerdown', start);
      // The first movement only starts the drag.
      let origin = start + 10;
      send('pointermove', origin);
      for (let change of changes) send('pointermove', origin + (change / capacity) * width);
      send('pointerup', origin);
    }

    it('changes all tanks from the water at the start of the drag', async () => {
      let performance = glidePerformanceFixture({ water });
      let { setWater, ...others } = props();
      let view = await render(PerformanceSheet, { ...others, performance, setWater });
      await expect.element(bar).toHaveTextContent('Water 113 / 195.8 L');

      let start = { Wing: 100, 'Outer wing': 10, Tail: 3 };
      drag(bar.element(), 195.8, [-13]);
      await vi.waitFor(() => expect(setWater).toHaveBeenLastCalledWith(100, start));
      await expect.element(bar).toHaveTextContent('100 / 195.8 L');

      let emptied = water.map((tank) => ({ ...tank, liters: 0 }));
      drag(bar.element(), 195.8, [-200]);
      await vi.waitFor(() => expect(setWater).toHaveBeenLastCalledWith(0, start));
      await view.rerender({ performance: glidePerformanceFixture({ water: emptied }) });
      drag(bar.element(), 195.8, [300]);
      let empty = { Wing: 0, 'Outer wing': 0, Tail: 0 };
      await vi.waitFor(() => expect(setWater).toHaveBeenLastCalledWith(195.8, empty));
    });

    it('does not change the water with a tap', async () => {
      let { setWater, ...others } = props();
      let performance = glidePerformanceFixture({ water });
      render(PerformanceSheet, { ...others, performance, setWater });
      await bar.click();
      expect(setWater).not.toHaveBeenCalled();
    });

    it('changes the water with the keyboard', async () => {
      let { setWater, ...others } = props();
      let performance = glidePerformanceFixture({ water });
      render(PerformanceSheet, { ...others, performance, setWater });
      (bar.element() as HTMLElement).focus();
      await userEvent.keyboard('{ArrowRight}');
      expect(setWater).toHaveBeenLastCalledWith(114, expect.anything());
      await userEvent.keyboard('{End}');
      expect(setWater).toHaveBeenLastCalledWith(195.8, expect.anything());
    });

    it('corrects each tank', async () => {
      let { setTankWater, ...others } = props();
      let performance = glidePerformanceFixture({ water });
      render(PerformanceSheet, { ...others, performance, setTankWater });
      await expect.element(page.getByRole('slider', { name: 'Wing' })).not.toBeInTheDocument();
      await button('Each tank').click();

      await button('Increase Wing by 1 L').click();
      expect(setTankWater).toHaveBeenLastCalledWith('Wing', 101);
      await button('Decrease Outer wing by 1 L').click();
      expect(setTankWater).toHaveBeenLastCalledWith('Outer wing', 9);
      let tail = page.getByRole('slider', { name: 'Tail' });
      await button('Increase Tail by 0.5 L').click();
      expect(setTankWater).toHaveBeenLastCalledWith('Tail', 3.5);
      drag(tail.element(), 5.8, [10]);
      await vi.waitFor(() => expect(setTankWater).toHaveBeenLastCalledWith('Tail', 5.8));
      await expect.element(tail).toHaveTextContent('Tail 5.8 / 5.8 L');
      await expect.element(button('Increase Tail by 0.5 L')).toBeDisabled();
    });

    it('uses the display unit', async () => {
      let { setTankWater, ...others } = props();
      let performance = glidePerformanceFixture({ water });
      let units = { ...metricUnits, volume: 'US gal' } as const;
      render(PerformanceSheet, { ...others, performance, units, setTankWater });
      await expect.element(bar).toHaveTextContent('Water 29.9 / 51.7 US gal');
      await button('Each tank').click();
      await button('Increase Wing by 0.2 US gal').click();
      let liters = expect.closeTo(26.6 * 3.785411784, 9);
      expect(setTankWater).toHaveBeenLastCalledWith('Wing', liters);
    });

    it('shows only the bar with one tank', async () => {
      let performance = glidePerformanceFixture({ water: water.slice(0, 1) });
      render(PerformanceSheet, { ...props(), performance });
      await expect.element(bar).toBeVisible();
      await expect.element(button('Each tank')).not.toBeInTheDocument();
    });

    it('is hidden without tanks', async () => {
      let performance = glidePerformanceFixture({ water: [] });
      render(PerformanceSheet, { ...props(), performance });
      await expect.element(button('Increase Bugs by 5 %')).toBeVisible();
      await expect.element(bar).not.toBeInTheDocument();
    });

    it('starts and stops the dump', async () => {
      let { setWaterDump, ...others } = props();
      let dump = { running: false, remainingSeconds: 117.4 };
      let view = await render(PerformanceSheet, {
        ...others,
        performance: glidePerformanceFixture({ water, dump }),
        setWaterDump,
      });
      await button('Dump 1:58').click();
      expect(setWaterDump).toHaveBeenLastCalledWith(true);

      dump = { running: true, remainingSeconds: 59.000000001 };
      await view.rerender({ performance: glidePerformanceFixture({ water, dump }) });
      await button('Stop 0:59').click();
      expect(setWaterDump).toHaveBeenLastCalledWith(false);
    });

    it('cannot dump empty tanks', async () => {
      let dump = { running: false, remainingSeconds: 0 };
      let performance = glidePerformanceFixture({ water, dump });
      render(PerformanceSheet, { ...props(), performance });
      await expect.element(button('Dump')).toBeDisabled();
    });

    it('hides the dump without a tank that has a dump time', async () => {
      let performance = glidePerformanceFixture({ water, dump: null });
      render(PerformanceSheet, { ...props(), performance });
      await expect.element(button('Each tank')).toBeVisible();
      await expect.element(page.getByText('Dump')).not.toBeInTheDocument();
    });

    it('shows an error after a failed start of the dump', async () => {
      let fail = vi.fn().mockRejectedValue(new Error('driver stopped'));
      let dump = { running: false, remainingSeconds: 60 };
      let performance = glidePerformanceFixture({ water, dump });
      render(PerformanceSheet, { ...props(), performance, setWaterDump: fail });
      await button('Dump 1:00').click();
      await expect
        .element(page.getByRole('alert'))
        .toHaveTextContent('Could not start or stop the dump.');
    });

    it('shows an error after a failed change', async () => {
      let fail = vi.fn().mockRejectedValue(new Error('driver stopped'));
      let performance = glidePerformanceFixture({ water });
      render(PerformanceSheet, { ...props(), performance, setWater: fail });
      (bar.element() as HTMLElement).focus();
      await userEvent.keyboard('{ArrowRight}');
      await expect
        .element(page.getByRole('alert'))
        .toHaveTextContent('Could not change the water.');
      await expect.element(bar).toHaveTextContent('113 / 195.8 L');
    });
  });
});
