import type { ComponentProps } from 'svelte';

import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { fleetFixture, NO_FUEL } from '#lib/aircraft.fixture.js';
import { glidePerformanceFixture } from '#lib/glide-performance.fixture.js';
import { loadFixture } from '#lib/load.fixture.js';
import { pilotsFixture } from '#lib/pilots.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import FlightSetupScreen from './FlightSetupScreen.svelte';

const [ls8, ask21] = fleetFixture().aircraft;

const props: ComponentProps<typeof FlightSetupScreen> = {
  aircraft: ls8!,
  configurationId: ls8!.configurations[0]!.id,
  pilot: pilotsFixture().pilots[0]!,
  load: loadFixture(),
  performance: glidePerformanceFixture(),
  units: metricUnits,
  onEnterEmptyMass: () => {},
};

describe('FlightSetupScreen.svelte', () => {
  it('shows all values and links to their pages', async () => {
    await render(FlightSetupScreen, {
      ...props,
      performance: glidePerformanceFixture({
        water: [{ name: 'Wing', capacityLiters: 190, liters: 100 }],
      }),
    });

    for (let [name, href] of [
      ['D-0008 LS 8, 15 m', '/aircraft'],
      ['Crew and baggage 85 kg', '/flight-setup/crew'],
      ['Water 100 L', '/flight-setup/water'],
      ['Equipment and ballast Nothing on board', '/flight-setup/equipment'],
    ]) {
      await expect.element(page.getByRole('link', { name })).toHaveAttribute('href', href);
    }
  });

  it('names the second person and the baggage', async () => {
    let load = loadFixture({ secondPerson: { mass: 70, inFront: false }, baggage: 5 });
    await render(FlightSetupScreen, {
      ...props,
      aircraft: ask21!,
      configurationId: ask21!.configurations[0]!.id,
      load,
      performance: glidePerformanceFixture({ water: [] }),
    });

    await expect
      .element(page.getByRole('link', { name: 'Crew and baggage 85 kg + 70 kg, baggage 5 kg' }))
      .toBeVisible();
    // The aircraft has only one configuration and no tanks.
    await expect.element(page.getByRole('link', { name: /^D-0021 ASK 21$/ })).toBeVisible();
    await expect.element(page.getByRole('link', { name: /^Water/ })).not.toBeInTheDocument();
  });

  it('names the equipment and the trim ballast on board', async () => {
    let [front, fin] = ls8!.presetEquipment;
    let ballast = ls8!.presetTrimBallast[0]!;
    let equipment = [
      { item: front!, onBoard: false },
      { item: fin!, onBoard: true },
    ];
    let trimBallast = [{ ballast, pieces: 2, maxPieces: 3 }];
    let screen = await render(FlightSetupScreen, {
      ...props,
      aircraft: { ...ls8!, equipment, trimBallast },
    });
    await expect
      .element(page.getByRole('link', { name: 'Equipment and ballast Fin battery, Nose 5 kg' }))
      .toBeVisible();

    await screen.rerender({ aircraft: { ...ls8!, equipment, trimBallast: [] } });
    await expect.element(page.getByRole('link', { name: /^Equipment Fin battery$/ })).toBeVisible();

    await screen.rerender({ aircraft: { ...ls8!, equipment: [], trimBallast } });
    await expect.element(page.getByRole('link', { name: 'Trim ballast Nose 5 kg' })).toBeVisible();

    await screen.rerender({ aircraft: { ...ls8!, equipment: [], trimBallast: [] } });
    await expect
      .element(page.getByRole('link', { name: /ballast|^Equipment/i }))
      .not.toBeInTheDocument();
  });

  it('shows the fuel only for an engine that needs fuel', async () => {
    let fuel = { capacityLiters: 22, consumptionLitersPerHour: 20, armMeters: 0.335 };
    let aircraft = { ...ls8!, engine: { type: 'selfLaunch' as const, drive: 'petrol' as const } };
    let screen = await render(FlightSetupScreen, {
      ...props,
      aircraft: { ...aircraft, fuel },
      load: loadFixture({ fuelLiters: 12 }),
    });
    await expect
      .element(page.getByRole('link', { name: 'Fuel 12 L' }))
      .toHaveAttribute('href', '/flight-setup/fuel');

    await screen.rerender({ load: loadFixture() });
    await expect.element(page.getByRole('link', { name: 'Fuel None' })).toBeVisible();

    await screen.rerender({ aircraft: { ...aircraft, fuel: NO_FUEL } });
    await expect.element(page.getByRole('link', { name: 'Fuel Capacity not set' })).toBeVisible();

    for (let engine of [null, { type: 'sustainer' as const, drive: 'electric' as const }]) {
      await screen.rerender({ aircraft: { ...ls8!, engine, fuel } });
      await expect.element(page.getByRole('link', { name: /^Fuel/ })).not.toBeInTheDocument();
    }
  });

  it('says that the tanks are empty', async () => {
    await render(FlightSetupScreen, props);

    await expect.element(page.getByRole('link', { name: 'Water None' })).toBeVisible();
  });
});
