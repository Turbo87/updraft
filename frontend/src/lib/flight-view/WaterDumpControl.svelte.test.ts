import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import { glidePerformanceFixture } from '#lib/glide-performance.fixture.js';
import WaterDumpControl from './WaterDumpControl.svelte';

const water = [
  { name: 'Wing', capacityLiters: 190, liters: 124 },
  { name: 'Tail', capacityLiters: 5.5, liters: 3.6 },
];
const running = glidePerformanceFixture({
  water,
  dump: { running: true, remainingSeconds: 116.5 },
});

it('shows the remaining water and stops the dump', async () => {
  let setWaterDump = vi.fn().mockResolvedValue(undefined);
  let onOpenPerformance = vi.fn();
  let props = { performance: running, unit: 'L' as const, setWaterDump, onOpenPerformance };
  let view = await render(WaterDumpControl, props);
  await expect
    .element(page.getByRole('link', { name: 'Performance: 128 L, 1:57 min' }))
    .toHaveTextContent('128 L 1:57 min');
  await page.getByRole('button', { name: 'Stop', exact: true }).click();
  expect(setWaterDump).toHaveBeenCalledExactlyOnceWith(false);
  expect(onOpenPerformance).not.toHaveBeenCalled();

  await view.rerender({ unit: 'US gal' });
  await expect.element(page.getByRole('link')).toHaveTextContent('33.7 US gal 1:57 min');
});

it('opens the performance sheet with a tap beside Stop', async () => {
  let setWaterDump = vi.fn();
  let onOpenPerformance = vi.fn();
  render(WaterDumpControl, { performance: running, unit: 'L', setWaterDump, onOpenPerformance });
  await page.getByRole('link').click();
  expect(onOpenPerformance).toHaveBeenCalledTimes(1);

  // The edge of the control above Stop belongs to the link.
  let { x, width, top } = page.getByRole('button').element().getBoundingClientRect();
  let edge = document.elementFromPoint(x + width / 2, top - 4) as HTMLElement;
  edge.click();
  expect(onOpenPerformance).toHaveBeenCalledTimes(2);
  expect(setWaterDump).not.toHaveBeenCalled();
});

it('shows only during a dump', async () => {
  let setWaterDump = vi.fn();
  let dump = { running: false, remainingSeconds: 116.5 };
  let performance = glidePerformanceFixture({ water, dump });
  let props = {
    performance: running,
    unit: 'L' as const,
    setWaterDump,
    onOpenPerformance: vi.fn(),
  };
  let view = await render(WaterDumpControl, props);
  await expect.element(page.getByRole('button')).toBeVisible();
  await view.rerender({ performance });
  await expect.element(page.getByRole('button')).not.toBeInTheDocument();
  await view.rerender({ performance: glidePerformanceFixture({ water: [], dump: null }) });
  await expect.element(page.getByRole('button')).not.toBeInTheDocument();
});

it('shows an error after a failed stop', async () => {
  let setWaterDump = vi.fn().mockRejectedValue(new Error('driver stopped'));
  render(WaterDumpControl, {
    performance: running,
    unit: 'L',
    setWaterDump,
    onOpenPerformance: vi.fn(),
  });
  await page.getByRole('button', { name: /Stop/ }).click();
  await expect
    .element(page.getByRole('alert'))
    .toHaveTextContent('Could not start or stop the dump.');
});

it.each(['L', 'US gal'] as const)('keeps its width during a dump in %s', async (unit) => {
  let props = { unit, setWaterDump: vi.fn(), onOpenPerformance: vi.fn() };
  let view = await render(WaterDumpControl, { ...props, performance: running });
  await document.fonts.ready;
  let control = page.getByRole('link').element().parentElement!;
  let widths = new Set<number>();
  for (let liters of [195.5, 188, 111, 100, 99, 11, 9, 1]) {
    let dump = { running: true, remainingSeconds: liters };
    let water = [{ name: 'Wing', capacityLiters: 195.5, liters }];
    await view.rerender({ performance: glidePerformanceFixture({ water, dump }) });
    widths.add(control.getBoundingClientRect().width);
  }
  expect([...widths]).toHaveLength(1);
});
