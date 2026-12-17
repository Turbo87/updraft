import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import { takeoffMassFixture } from '#lib/load.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import TakeoffMassCard from './TakeoffMassCard.svelte';

const card = page.getByRole('button', { name: 'Takeoff mass' });
const dialog = page.getByRole('dialog', { name: 'Takeoff mass' });

const props = { wingLoading: 33.1, units: metricUnits, onEnterEmptyMass: () => {} };

describe('TakeoffMassCard.svelte', () => {
  it('shows the takeoff mass against the maximum', async () => {
    await render(TakeoffMassCard, { ...props, takeoffMass: takeoffMassFixture() });

    await expect.element(card).toHaveTextContent(/348 of 525 kg\s*177 kg left/);
    await expect.element(card).toHaveTextContent('Wing loading 33.1 kg/m²');
  });

  it('warns when the mass is too high', async () => {
    let water = { part: { type: 'water' as const, tank: 'Wing' }, kilograms: 190 };
    await render(TakeoffMassCard, { ...props, takeoffMass: takeoffMassFixture([water], 525) });

    await expect.element(card).toHaveTextContent(/538 of 525 kg\s*13 kg too heavy/);
  });

  it('warns about less than one kilogram', async () => {
    await render(TakeoffMassCard, { ...props, takeoffMass: takeoffMassFixture([], 347.3) });

    await expect.element(card).toHaveTextContent('1 kg too heavy');
  });

  it('shows the mass without a maximum', async () => {
    await render(TakeoffMassCard, { ...props, takeoffMass: takeoffMassFixture([], null) });

    await expect.element(card).toHaveTextContent(/348 kg/);
    await expect.element(card).not.toHaveTextContent('left');
  });

  it('lists each mass in the details', async () => {
    let takeoffMass = takeoffMassFixture([
      { part: { type: 'secondPerson' }, kilograms: 70 },
      { part: { type: 'baggage' }, kilograms: 5.5 },
      { part: { type: 'water', tank: 'Wing' }, kilograms: 20 },
    ]);
    await render(TakeoffMassCard, { ...props, takeoffMass });

    await card.click();
    let items = dialog.getByRole('listitem');
    for (let [index, text] of [
      'Empty aircraft 262.5 kg',
      'Pilot 85 kg',
      'Second person 70 kg',
      'Baggage 5.5 kg',
      'Water: Wing 20 kg',
    ].entries()) {
      await expect.element(items.nth(index)).toHaveTextContent(text);
    }
  });

  it('asks only in the details to check the typical empty mass', async () => {
    let onEnterEmptyMass = vi.fn();
    let takeoffMass = { ...takeoffMassFixture(), emptyMassFromPreset: true };
    await render(TakeoffMassCard, { ...props, onEnterEmptyMass, takeoffMass });

    await expect.element(card).not.toHaveTextContent('Typical');
    await card.click();
    await expect
      .element(dialog.getByRole('listitem').first())
      .toHaveTextContent(/Empty aircraft\s*Default, please check\s*262.5 kg/);
    await dialog.getByRole('button', { name: 'Enter your empty mass' }).click();
    expect(onEnterEmptyMass).toHaveBeenCalledOnce();
  });

  it('does not ask for an empty mass that the pilot entered', async () => {
    await render(TakeoffMassCard, { ...props, takeoffMass: takeoffMassFixture() });

    await card.click();
    await expect.element(dialog.getByText('Empty aircraft')).toBeVisible();
    await expect
      .element(dialog.getByRole('button', { name: /empty mass/ }))
      .not.toBeInTheDocument();
  });

  it('asks for the empty mass without a takeoff mass', async () => {
    let onEnterEmptyMass = vi.fn();
    await render(TakeoffMassCard, { ...props, onEnterEmptyMass, takeoffMass: null });

    await expect.element(page.getByText('Takeoff mass unknown')).toBeVisible();
    await expect.element(page.getByText(/Wing loading/)).not.toBeInTheDocument();
    await page.getByRole('button', { name: 'Enter empty mass' }).click();
    expect(onEnterEmptyMass).toHaveBeenCalledOnce();
  });
});
