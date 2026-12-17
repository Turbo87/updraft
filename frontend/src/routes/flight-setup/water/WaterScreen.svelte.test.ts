import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { glidePerformanceFixture } from '#lib/glide-performance.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import WaterScreen from './WaterScreen.svelte';

describe('WaterScreen.svelte', () => {
  it('has buttons for small steps with a single tank', async () => {
    let setTankWater = vi.fn().mockResolvedValue(undefined);
    await render(WaterScreen, {
      performance: glidePerformanceFixture({
        water: [{ name: 'Wing', capacityLiters: 190, liters: 150 }],
      }),
      takeoffMass: null,
      units: metricUnits,
      setWater: async () => {},
      setTankWater,
      onEnterValue: () => {},
    });

    await page.getByRole('button', { name: 'Increase Wing by 1 L' }).click();

    expect(setTankWater).toHaveBeenCalledExactlyOnceWith('Wing', 151);
    expect(page.getByRole('slider').elements()).toHaveLength(1);
  });
});
