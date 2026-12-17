import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import { centerOfGravityFixture } from '#lib/center-of-gravity.fixture.js';
import { takeoffMassFixture } from '#lib/load.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import TakeoffMassCard from './TakeoffMassCard.svelte';

const card = page.getByRole('button', { name: 'Takeoff mass' });
const dialog = page.getByRole('dialog', { name: 'Takeoff mass' });

const props = { wingLoading: 33.1, units: metricUnits, onEnterValue: () => {} };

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
    let onEnterValue = vi.fn();
    let takeoffMass = { ...takeoffMassFixture(), emptyMassFromPreset: true };
    await render(TakeoffMassCard, { ...props, onEnterValue, takeoffMass });

    await expect.element(card).not.toHaveTextContent('Typical');
    await card.click();
    await expect
      .element(dialog.getByRole('listitem').first())
      .toHaveTextContent(/Empty aircraft\s*Default, please check\s*262.5 kg/);
    await dialog.getByRole('button', { name: 'Enter your empty mass' }).click();
    expect(onEnterValue).toHaveBeenCalledOnce();
  });

  it('does not ask for an empty mass that the pilot entered', async () => {
    await render(TakeoffMassCard, { ...props, takeoffMass: takeoffMassFixture() });

    await card.click();
    await expect.element(dialog.getByText('Empty aircraft').first()).toBeVisible();
    await expect
      .element(dialog.getByRole('button', { name: /empty mass/ }))
      .not.toBeInTheDocument();
  });

  it('shows the center of gravity only in the details', async () => {
    let takeoffMass = { ...takeoffMassFixture(), centerOfGravity: centerOfGravityFixture() };
    await render(TakeoffMassCard, { ...props, takeoffMass });

    await expect.element(card).not.toHaveTextContent(/center of gravity/i);
    await card.click();
    await expect.element(dialog.getByText(/^340\smm,\s*within the limits$/)).toBeVisible();
  });

  it('warns when the center of gravity is outside the limits', async () => {
    let { dump } = centerOfGravityFixture();
    let withResult = (values: Parameters<typeof centerOfGravityFixture>[0]) => ({
      ...props,
      takeoffMass: { ...takeoffMassFixture(), centerOfGravity: centerOfGravityFixture(values) },
    });
    let view = await render(TakeoffMassCard, withResult({ problem: 'tooFarForward' }));
    await expect.element(card).toHaveTextContent('Center of gravity too far forward');

    await view.rerender(withResult({ dump: { ...dump!, problem: 'tooFarAft' } }));
    await expect
      .element(card)
      .toHaveTextContent('Center of gravity too far aft during the water dump');
    await expect.element(card).not.toHaveTextContent('forward');

    // The warning about the current point is more important than a later one.
    let both = { problem: 'tooFarAft' as const, dump: { ...dump!, problem: 'tooFarAft' as const } };
    await view.rerender(withResult(both));
    await expect.element(card).toHaveTextContent(/Center of gravity too far aft(?! during)/);

    await view.rerender(withResult({ problem: 'massTooHigh' }));
    await expect.element(card).toHaveTextContent('Mass above the center of gravity limits');
  });

  it('says nothing about the caution zone outside of the details', async () => {
    let centerOfGravity = centerOfGravityFixture({ inCautionZone: true });
    await render(TakeoffMassCard, {
      ...props,
      takeoffMass: { ...takeoffMassFixture(), centerOfGravity },
    });

    await expect.element(card).toBeVisible();
    await expect.element(card).not.toHaveTextContent(/caution|center of gravity/i);
  });

  it('warns only once when the mass is above the maximum takeoff mass', async () => {
    let centerOfGravity = centerOfGravityFixture({ problem: 'massTooHigh' });
    let takeoffMass = { ...takeoffMassFixture([], 340), centerOfGravity };
    await render(TakeoffMassCard, { ...props, takeoffMass });

    await expect.element(card).toHaveTextContent('too heavy');
    await expect.element(card).not.toHaveTextContent(/center of gravity/i);
  });

  it('opens the page with a missing arm from the details', async () => {
    let onEnterValue = vi.fn();
    await render(TakeoffMassCard, { ...props, onEnterValue, takeoffMass: takeoffMassFixture() });

    await expect.element(card).not.toHaveTextContent(/center of gravity/i);
    await card.click();
    await dialog.getByRole('button', { name: 'Empty aircraft No arm' }).click();
    expect(onEnterValue).toHaveBeenCalledExactlyOnceWith({ type: 'emptyAircraft' });
  });

  it('asks for the empty mass without a takeoff mass', async () => {
    let onEnterValue = vi.fn();
    await render(TakeoffMassCard, { ...props, onEnterValue, takeoffMass: null });

    await expect.element(page.getByText('Takeoff mass unknown')).toBeVisible();
    await expect.element(page.getByText(/Wing loading/)).not.toBeInTheDocument();
    await page.getByRole('button', { name: 'Enter empty mass' }).click();
    expect(onEnterValue).toHaveBeenCalledOnce();
  });
});
