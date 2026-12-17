import type { ComponentProps } from 'svelte';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../app.css';
import 'virtual:uno.css';

import { fleetFixture } from '#lib/aircraft.fixture.js';
import { loadFixture } from '#lib/load.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import EquipmentOnBoardScreen from './EquipmentOnBoardScreen.svelte';

const [ls8, ask21] = fleetFixture().aircraft;
const nose = ls8!.presetTrimBallast[0]!;

const fin = page.getByRole('switch', { name: 'Fin battery' });
const more = page.getByRole('button', { name: 'Increase Nose by 2.5 kg' });
const less = page.getByRole('button', { name: 'Decrease Nose by 2.5 kg' });
const heading = (name: string) => page.getByRole('heading', { name, exact: true });

async function renderScreen(values: Partial<ComponentProps<typeof EquipmentOnBoardScreen>> = {}) {
  let onChange = vi.fn().mockResolvedValue(undefined);
  await render(EquipmentOnBoardScreen, {
    aircraft: ls8!,
    takeoffMass: loadFixture().takeoffMass,
    wingLoading: 33,
    units: metricUnits,
    onChange,
    onEnterEmptyMass: () => {},
    ...values,
  });
  return onChange;
}

function withPieces(pieces: number) {
  return { ...ls8!, trimBallast: [{ ballast: nose, pieces, maxPieces: 3 }] };
}

describe('EquipmentOnBoardScreen.svelte', () => {
  it('switches equipment on and off', async () => {
    let onChange = await renderScreen();
    await expect.element(fin).not.toBeChecked();

    await fin.click();
    expect(onChange.mock.calls).toEqual([
      [{ type: 'equipmentOnBoard', name: 'Fin battery', onBoard: true }],
    ]);
  });

  it('changes the trim ballast in full pieces', async () => {
    let onChange = await renderScreen({ aircraft: withPieces(1) });
    await expect.element(page.getByText('1 of 3 pieces')).toBeVisible();
    await expect.element(page.getByText('2.5 kg', { exact: true })).toBeVisible();

    await more.click();
    // The core did not publish the new number yet.
    await expect.element(page.getByText('5 kg', { exact: true })).toBeVisible();
    await more.click();
    await expect.element(more).toBeDisabled();

    expect(onChange.mock.calls).toEqual([
      [{ type: 'trimBallastPieces', name: 'Nose', pieces: 2 }],
      [{ type: 'trimBallastPieces', name: 'Nose', pieces: 3 }],
    ]);
  });

  it('cannot remove more pieces than the aircraft has', async () => {
    await renderScreen();
    await expect.element(page.getByText('0 kg', { exact: true })).toBeVisible();
    await expect.element(less).toBeDisabled();
  });

  it('shows the stored state again when a change fails', async () => {
    let onChange = await renderScreen();
    onChange.mockRejectedValue(new Error('driver stopped'));

    await fin.click();
    await expect.element(page.getByRole('alert')).toHaveTextContent('Could not save the change.');
    await expect.element(fin).not.toBeChecked();
  });

  it('names only the parts that the aircraft has', async () => {
    await renderScreen();
    await expect.element(heading('Equipment and ballast')).toBeVisible();
    await expect.element(heading('Equipment')).toBeVisible();
    await expect.element(heading('Trim ballast')).toBeVisible();
  });

  it('has no section headings with only one part', async () => {
    await renderScreen({ aircraft: ask21! });
    await expect.element(heading('Trim ballast')).toBeVisible();
    expect(page.getByRole('heading', { name: 'Trim ballast' }).elements()).toHaveLength(1);
    await expect.element(heading('Equipment')).not.toBeInTheDocument();
  });
});
