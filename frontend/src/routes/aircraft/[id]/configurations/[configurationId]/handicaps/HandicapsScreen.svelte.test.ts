import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';

import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import '../../../../../../app.css';
import 'virtual:uno.css';

import { fleetFixture } from '#lib/aircraft.fixture.js';
import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import HandicapsScreen from './HandicapsScreen.svelte';

const preset = fleetFixture().aircraft[0]!.configurations[0]!;
const { id: configurationId } = preset;

const dmst = page.getByRole('textbox', { name: 'DMSt index' });
const olc = page.getByRole('textbox', { name: 'OLC handicap' });
const restore = page.getByRole('button', { name: 'Use “108” from the preset' });

async function renderScreen(values: Partial<PublishedAircraftConfiguration> = {}) {
  let onChange = vi.fn().mockResolvedValue(undefined);
  await render(HandicapsScreen, {
    configuration: { ...preset, ...values },
    subtitle: 'D-0008, 15 m',
    backHref: '/aircraft',
    backLabel: 'Back to the configuration',
    onChange,
  });
  return onChange;
}

afterEach(() => applyLocaleSetting('en'));

describe('HandicapsScreen.svelte', () => {
  it('shows the values of the preset without a button', async () => {
    await renderScreen();

    await expect.element(dmst).toHaveValue('108');
    await expect.element(olc).toHaveValue('108');
    await expect.element(restore).not.toBeInTheDocument();
  });

  it('saves each value alone', async () => {
    let onChange = await renderScreen();

    await dmst.fill('107,5');
    await userEvent.keyboard('{Enter}');
    expect(onChange.mock.calls).toEqual([
      [{ type: 'dmstIndex', configurationId, dmstIndex: 107.5 }],
    ]);

    await olc.fill('106');
    await userEvent.keyboard('{Enter}');
    expect(onChange).toHaveBeenLastCalledWith({
      type: 'olcHandicap',
      configurationId,
      olcHandicap: 106,
    });
  });

  it('restores a value of the preset', async () => {
    let onChange = await renderScreen({ olcHandicap: 106 });

    await restore.click();
    expect(onChange.mock.calls).toEqual([
      [{ type: 'olcHandicap', configurationId, olcHandicap: null }],
    ]);
  });

  it('uses the decimal comma in German', async () => {
    applyLocaleSetting('de');
    await renderScreen({ dmstIndex: 107.5 });

    await expect.element(page.getByRole('textbox', { name: 'DMSt-Index' })).toHaveValue('107,5');
  });

  it('rejects a value that is not above 0', async () => {
    let onChange = await renderScreen();

    for (let text of ['0', '-5', 'abc']) {
      await dmst.fill(text);
      await userEvent.keyboard('{Enter}');
      await expect.element(page.getByRole('alert')).toHaveTextContent('Enter a number above 0.');
    }
    expect(onChange).not.toHaveBeenCalled();
  });

  it('shows and removes values that the preset does not have', async () => {
    let onChange = await renderScreen({
      dmstIndex: null,
      presetDmstIndex: null,
      olcHandicap: 106,
      presetOlcHandicap: null,
    });

    await expect.element(dmst).toHaveValue('');
    await expect.element(dmst).toHaveAttribute('placeholder', 'Not set');
    await expect.element(page.getByText(/does not know the preset/)).not.toBeInTheDocument();

    await olc.fill('');
    await userEvent.keyboard('{Enter}');
    expect(onChange.mock.calls).toEqual([
      [{ type: 'olcHandicap', configurationId, olcHandicap: null }],
    ]);
  });

  it('says that the preset is unknown', async () => {
    await renderScreen({ presetPolar: null });

    await expect.element(page.getByText(/does not know the preset/)).toBeVisible();
  });
});
