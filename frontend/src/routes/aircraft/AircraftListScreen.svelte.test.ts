import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { aircraftFixture, fleetFixture } from '#lib/aircraft.fixture.js';
import AircraftListScreen from './AircraftListScreen.svelte';

const fleet = fleetFixture();
const [ls8, ask21] = fleet.aircraft;

describe('AircraftListScreen.svelte', () => {
  it('selects an aircraft together with one of its configurations', async () => {
    let onSelect = vi.fn().mockResolvedValue(undefined);
    render(AircraftListScreen, { aircraft: fleet, onSelect, onAdd: vi.fn() });

    let active = page.getByRole('button', { name: 'Fly D-0008, 15 m' });
    await expect.element(active).toHaveAttribute('aria-pressed', 'true');
    let other = page.getByRole('button', { name: 'Fly D-0008, 18 m' });
    await expect.element(other).toHaveAttribute('aria-pressed', 'false');

    await other.click();
    expect(onSelect).toHaveBeenLastCalledWith(ls8!.id, ls8!.configurations[1]!.id);

    await page.getByRole('button', { name: 'Fly this one: D-0021' }).click();
    expect(onSelect).toHaveBeenLastCalledWith(ask21!.id, ask21!.configurations[0]!.id);
  });

  it('shows an active aircraft with one configuration as selected', async () => {
    render(AircraftListScreen, { aircraft: aircraftFixture(), onSelect: vi.fn(), onAdd: vi.fn() });

    let card = page.getByRole('group', { name: 'D-1234' });
    await expect.element(card).toHaveAttribute('aria-current', 'true');
    await expect.element(card).toHaveTextContent('LS 8, example');
    await expect
      .element(card.getByRole('button', { name: 'Active: D-1234' }))
      .toHaveAttribute('aria-pressed', 'true');
    await expect
      .element(card.getByRole('link', { name: 'Edit D-1234' }))
      .toHaveAttribute('href', `/aircraft/${aircraftFixture().aircraft[0]!.id}`);
  });

  it('sorts the aircraft by the registration that they show', async () => {
    let [example] = aircraftFixture().aircraft;
    let glider = { ...ask21!, id: 'glider', registration: 'D-KXXL' };
    let aircraft = { ...fleet, aircraft: [glider, example!, ask21!, ls8!] };
    render(AircraftListScreen, { aircraft, onSelect: vi.fn(), onAdd: vi.fn() });

    await expect.element(page.getByRole('group', { name: 'D-KXXL' })).toBeVisible();
    let names = page.getByRole('group').elements();
    expect(names.map((card) => card.getAttribute('aria-label'))).toEqual([
      'D-0008',
      'D-0021',
      'D-1234',
      'D-KXXL',
    ]);
  });

  it('reports a rejected selection and allows another attempt', async () => {
    let onSelect = vi.fn().mockRejectedValueOnce(new Error('driver stopped'));
    onSelect.mockResolvedValueOnce(undefined);
    render(AircraftListScreen, { aircraft: fleet, onSelect, onAdd: vi.fn() });

    let other = page.getByRole('button', { name: 'Fly D-0008, 18 m' });
    await other.click();
    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Could not change the aircraft. Try again.');

    await other.click();
    await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
  });
});
