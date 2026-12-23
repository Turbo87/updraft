import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import { ls8SuggestionsFixture } from '#lib/aircraft-presets.fixture.js';
import { aircraftFixture, fleetFixture } from '#lib/aircraft.fixture.js';
import IdentityScreen from './IdentityScreen.svelte';

const ls8 = fleetFixture().aircraft[0]!;
const example = aircraftFixture().aircraft[0]!;
const { records } = ls8SuggestionsFixture();

const registration = page.getByRole('textbox', { name: 'Registration' });
const competitionId = page.getByRole('textbox', { name: 'Competition ID' });
const typeName = page.getByRole('textbox', { name: 'Type' });
const otherRadioId = page.getByRole('textbox', { name: 'Other ID' });

function button(name: string) {
  return page.getByRole('button', { name, exact: true });
}

function renderScreen(
  values: Partial<PublishedAircraft> = {},
  {
    aircraft = ls8,
    flarmRadioIds = [] as string[],
    onChange = vi.fn().mockResolvedValue(undefined),
    withRecords = false,
  } = {},
) {
  let props = {
    aircraft: { ...aircraft, ...values },
    otherRegistrations: ['D-0021'],
    records: withRecords ? records : [],
    flarmRadioIds,
    onChange,
  };
  return { onChange, props, screen: render(IdentityScreen, props) };
}

describe('IdentityScreen.svelte', () => {
  it('saves a registration when the pilot leaves the field', async () => {
    let { onChange } = renderScreen();
    await expect.element(registration).toHaveAttribute('autocapitalize', 'characters');

    await registration.fill(' d-0022');
    expect(onChange).not.toHaveBeenCalled();
    await competitionId.click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith({
      type: 'registration',
      registration: 'D-0022',
    });
  });

  it('saves with Enter and closes the keyboard', async () => {
    let { onChange } = renderScreen();
    await expect.element(competitionId).toHaveAttribute('autocapitalize', 'characters');

    await competitionId.fill('aB ');
    await userEvent.keyboard('{Enter}');
    expect(onChange).toHaveBeenCalledExactlyOnceWith({
      type: 'competitionId',
      competitionId: 'aB',
    });
    await expect.element(competitionId).not.toHaveFocus();
  });

  it('does not save an unchanged value', async () => {
    let { onChange } = renderScreen();
    await registration.fill('d-0008');
    await userEvent.tab();
    await expect.element(registration).toHaveValue('D-0008');
    expect(onChange).not.toHaveBeenCalled();
  });

  it('removes the competition ID', async () => {
    let { onChange } = renderScreen();
    await competitionId.fill('');
    await userEvent.tab();
    expect(onChange).toHaveBeenCalledExactlyOnceWith({
      type: 'competitionId',
      competitionId: null,
    });
  });

  it('rejects an empty registration', async () => {
    let { onChange } = renderScreen();
    await registration.fill(' ');
    await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
    await userEvent.tab();
    await expect.element(page.getByRole('alert')).toHaveTextContent('Enter a registration.');
    expect(onChange).not.toHaveBeenCalled();

    await registration.fill('D');
    await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
  });

  it('limits the length of each text', async () => {
    renderScreen({ registration: null, typeName: null, competitionId: null });

    for (let [field, limit] of [
      [registration, 100],
      [typeName, 100],
      [competitionId, 10],
    ] as const) {
      await userEvent.type(field, 'A'.repeat(limit + 1));
      await expect.element(field).toHaveValue('A'.repeat(limit));
    }
  });

  it('permits the example aircraft without a registration', async () => {
    let { onChange } = renderScreen({}, { aircraft: example });
    await expect
      .element(page.getByText('This is an example aircraft until you enter a registration.'))
      .toBeVisible();
    await registration.click();
    await userEvent.tab();
    await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
    expect(onChange).not.toHaveBeenCalled();
  });

  it('says that another aircraft has the registration', async () => {
    renderScreen();
    await registration.fill('d0021');
    await expect.element(page.getByText('D0021 is already in your list.')).toBeVisible();
  });

  it('keeps the text and tries again when the change fails', async () => {
    let onChange = vi.fn().mockRejectedValueOnce(new Error('driver stopped')).mockResolvedValue({});
    renderScreen({}, { onChange });
    await registration.fill('D-0022');
    await userEvent.tab();
    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Could not save the change. Try again.');
    await expect.element(registration).toHaveValue('D-0022');

    await registration.click();
    await userEvent.tab();
    expect(onChange).toHaveBeenCalledTimes(2);
    await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
  });

  it('restores the name of the type from the preset', async () => {
    let { onChange, props, screen } = renderScreen();
    let { rerender } = await screen;
    let restore = button('Use “LS 8” from the preset');
    await expect.element(restore).not.toBeInTheDocument();
    await typeName.fill('LS 8-a');
    await userEvent.tab();
    expect(onChange).toHaveBeenCalledExactlyOnceWith({ type: 'typeName', typeName: 'LS 8-a' });

    await rerender({ ...props, aircraft: { ...ls8, typeName: 'LS 8-a' } });
    await restore.click();
    expect(onChange).toHaveBeenLastCalledWith({ type: 'typeName', typeName: null });
    await rerender(props);
    await expect.element(typeName).toHaveValue('LS 8');
    await expect.element(restore).not.toBeInTheDocument();
  });

  it('suggests the type only for an aircraft without a preset', async () => {
    let { screen } = renderScreen({}, { withRecords: true });
    await expect.element(button('Aircraft database: LS-8')).not.toBeInTheDocument();
    await (await screen).unmount();

    let { onChange } = renderScreen(
      { presetId: null, presetTypeName: null, typeName: null },
      { withRecords: true },
    );
    await button('Aircraft database: LS-8').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith({ type: 'typeName', typeName: 'LS-8' });
  });

  it('offers the other competition IDs from the aircraft database', async () => {
    let { onChange } = renderScreen({}, { withRecords: true });
    await expect.element(button('Aircraft database: L8')).not.toBeInTheDocument();
    await button('Aircraft database: 4X').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith({
      type: 'competitionId',
      competitionId: '4X',
    });
  });

  it('adds a radio ID from the aircraft database with one tap', async () => {
    let { onChange } = renderScreen({ radioIds: ['3E0008'] }, { withRecords: true });
    await expect.element(page.getByText('Aircraft database: LS-8, 4X')).toBeVisible();
    await expect.element(button('Add 3E0008')).not.toBeInTheDocument();
    await button('Add DD0008').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith({ type: 'addRadioId', radioId: 'DD0008' });
  });

  it('marks the radio ID of the connected FLARM in the list', async () => {
    renderScreen({ radioIds: ['3E0008', 'DD0008'] }, { flarmRadioIds: ['DD0008'] });
    await expect
      .element(page.getByRole('listitem').filter({ hasText: 'DD0008' }))
      .toHaveTextContent(/^DD0008\s*Connected FLARM$/);
    await expect
      .element(page.getByRole('listitem').filter({ hasText: '3E0008' }))
      .toHaveTextContent(/^3E0008$/);
    await expect.element(button('Add DD0008')).not.toBeInTheDocument();
  });

  it('offers the radio ID of the connected FLARM once', async () => {
    let { onChange } = renderScreen(
      { radioIds: ['3E0008'] },
      { flarmRadioIds: ['DD0008', 'ABC123', 'ABC123'], withRecords: true },
    );
    await expect
      .element(page.getByRole('listitem').filter({ hasText: 'DD0008' }))
      .toHaveTextContent(/^DD0008\s*Connected FLARM\s*Aircraft database: LS-8, 4X$/);
    await button('Add ABC123').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith({ type: 'addRadioId', radioId: 'ABC123' });
  });

  it('removes a radio ID', async () => {
    let { onChange } = renderScreen();
    await button('Remove DD0008').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith({ type: 'removeRadioId', radioId: 'DD0008' });
  });

  it('adds a radio ID that the pilot enters', async () => {
    let { onChange } = renderScreen({ radioIds: [] });
    await otherRadioId.fill('DD00G8');
    await userEvent.keyboard('{Enter}');
    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Enter six characters, 0 to 9 and A to F.');
    expect(onChange).not.toHaveBeenCalled();

    await otherRadioId.fill('dd0008');
    await button('Add').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith({ type: 'addRadioId', radioId: 'DD0008' });
    await expect.element(otherRadioId).toHaveValue('');
    await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
  });

  it('reports a radio ID that could not be saved', async () => {
    let onChange = vi.fn().mockRejectedValue(new Error('driver stopped'));
    renderScreen({}, { onChange });
    await button('Remove DD0008').click();
    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Could not save the change. Try again.');
  });
});
